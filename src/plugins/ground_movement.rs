use {
    bevy::{
        ecs::{lifecycle::HookContext, world::DeferredWorld},
        prelude::*,
    },
    i_triangle::float::triangulatable::Triangulatable,
    petgraph::{graph::UnGraph, matrix_graph::NodeIndex},
    std::{collections::HashMap, iter},
    tinyvec::ArrayVec,
};

pub struct GroundMovementPlugin;

impl Plugin for GroundMovementPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(update_graph);
    }
}

#[derive(Component)]
#[component(immutable)]
#[component(on_insert = trigger_update_graph)]
pub struct Obstacle(pub Vec<[f32; 2]>);

#[derive(Event)]
struct UpdateGraph;

fn trigger_update_graph(mut world: DeferredWorld, _: HookContext) {
    world.trigger(UpdateGraph);
}

#[derive(Resource)]
struct Graph(pub UnGraph<[Vec2; 3], ()>);

fn update_graph(_: On<UpdateGraph>, obstacles: Query<&Obstacle>, mut old_graph: ResMut<Graph>) {
    let map = vec![[250., 250.], [-250., 250.], [-250., -250.], [250., -250.]];
    let obstacles = obstacles.iter().map(|o| o.0.clone());

    let contour = iter::once(map).chain(obstacles);

    let triangulation = contour
        .collect::<Vec<_>>()
        .triangulate()
        .to_triangulation::<usize>();

    let mut edges_triangles = HashMap::<Edge, ArrayVec<[NodeIndex<u32>; 2]>>::new();

    let mut graph = UnGraph::new_undirected();

    for &idxs @ [a, b, c] in triangulation.indices.array_windows::<3>() {
        let edges = [[a, b], [b, c], [c, a]].map(Edge::new);

        let triangle = idxs.map(|i| triangulation.points[i].into());

        let idx = graph.add_node(triangle);

        for edge in edges {
            edges_triangles.entry(edge).or_default().push(idx);
        }
    }

    for triangles in edges_triangles.values() {
        if let &[a, b] = triangles.as_slice() {
            graph.add_edge(a, b, ());
        }
    }

    old_graph.0 = graph;
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Edge([usize; 2]);

impl Edge {
    pub fn new([a, b]: [usize; 2]) -> Self {
        if a == b {
            panic!("indexes must not be same");
        }

        Self([a.min(b), a.max(b)])
    }
}
