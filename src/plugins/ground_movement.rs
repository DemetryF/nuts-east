use {
    bevy::{
        ecs::{lifecycle::HookContext, world::DeferredWorld},
        prelude::*,
    },
    i_triangle::float::triangulatable::Triangulatable,
    petgraph::graph::UnGraph,
    std::{collections::HashMap, iter},
    tinyvec::ArrayVec,
};

pub struct GroundMovementPlugin;

impl Plugin for GroundMovementPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(update_graph)
            .init_resource::<Graph>()
            .add_systems(PostStartup, |mut commands: Commands| {
                commands.trigger(UpdateGraph)
            });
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

#[derive(Resource, Default, Deref, DerefMut)]
struct Graph(pub UnGraph<Triangle, ()>);

#[derive(Component, Default, Clone)]
struct VisualLine;

fn update_graph(
    _: On<UpdateGraph>,
    obstacles: Query<&Obstacle>,
    mut graph: ResMut<Graph>,
    lines: Query<Entity, With<VisualLine>>,
    mut commands: Commands,
) {
    for line in lines {
        commands.entity(line).despawn();
    }

    graph.clear();

    let map = vec![[-100., -100.], [100., -100.], [100., 100.], [-100., 100.]];
    let obstacles = obstacles.iter().map(|o| o.0.clone());

    let contour = iter::once(map).chain(obstacles);

    let triangulation = contour
        .collect::<Vec<_>>()
        .triangulate_as::<i64>()
        .into_delaunay()
        .to_triangulation::<usize>();

    let mut edges_triangles = HashMap::<_, ArrayVec<[_; 2]>>::new();

    for idxs in triangulation.indices.chunks_exact(3) {
        let Ok(idxs @ [a, b, c]) = <[_; 3]>::try_from(idxs) else {
            unreachable!();
        };

        let edges = [[a, b], [b, c], [c, a]].map(Edge::new);

        let triangle = idxs.map(|i| triangulation.points[i].into());

        let idx = graph.add_node(Triangle(triangle));

        for edge in edges {
            edges_triangles.entry(edge).or_default().push(idx);
        }
    }

    for &edge in edges_triangles.keys() {
        let edge = (edge.0).map(|i| {
            let vec = Vec2::from_array(triangulation.points[i]);

            Vec3::new(vec.x, 2., vec.y)
        });

        commands.spawn_scene(bsn! {
            Mesh3d(asset_value(Segment3d { vertices: edge }))
            MeshMaterial3d<StandardMaterial>(asset_value(Color::WHITE))
            VisualLine
        });
    }

    for triangles in edges_triangles.values() {
        if let &[a, b] = triangles.as_slice() {
            graph.add_edge(a, b, ());
        }
    }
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

pub struct Triangle([Vec2; 3]);

impl Triangle {
    pub fn center(self) -> Vec2 {
        self.0.iter().sum::<Vec2>() / 3.
    }
}
