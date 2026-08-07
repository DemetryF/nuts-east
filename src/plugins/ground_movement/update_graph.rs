use {
    crate::plugins::{
        Obstacle,
        ground_movement::{Graph, GraphEdge, Triangle, UpdateGraph},
    },
    bevy::prelude::*,
    i_triangle::float::triangulatable::Triangulatable,
    std::{collections::HashMap, iter},
    tinyvec::ArrayVec,
};

#[derive(Component, Default, Clone)]
pub struct VisualLine;

pub fn update_graph(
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

        let edges = [[a, b], [b, c], [c, a]].map(IdxEdge::new);

        let triangle = idxs.map(|i| triangulation.points[i].into());

        let idx = graph.add_node(Triangle(triangle));

        for edge in edges {
            edges_triangles.entry(edge).or_default().push(idx);
        }
    }

    // GRAPH VISUALISING
    // for &edge in edges_triangles.keys() {
    //     let edge = (edge.0).map(|i| {
    //         let vec = Vec2::from_array(triangulation.points[i]);

    //         Vec3::new(vec.x, 2., vec.y)
    //     });

    //     commands.spawn_scene(bsn! {
    //         Mesh3d(asset_value(Segment3d { vertices: edge }))
    //         MeshMaterial3d<StandardMaterial>(asset_value(Color::WHITE))
    //         VisualLine
    //     });
    // }

    for (edge, triangles) in edges_triangles {
        if let &[a, b] = triangles.as_slice() {
            let dist = graph[a].center().distance(graph[b].center());
            let side = edge.0.map(|i| triangulation.points[i].into());

            let edge = GraphEdge { dist, side };

            graph.add_edge(a, b, edge);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct IdxEdge([usize; 2]);

impl IdxEdge {
    pub fn new([a, b]: [usize; 2]) -> Self {
        if a == b {
            panic!("indexes must not be same");
        }

        Self([a.min(b), a.max(b)])
    }
}
