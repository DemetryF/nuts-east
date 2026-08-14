use crate::plugins::Obstacle;
use bevy::prelude::*;
use i_triangle::float::triangulatable::Triangulatable;
use itertools::Itertools;
use petgraph::graph::{NodeIndex, UnGraph};
use std::iter;

#[derive(Resource)]
pub struct Graph(pub UnGraph<Vec2, f32>);

#[derive(Resource)]
pub struct Triangles(Vec<[NodeIndex; 3]>);

#[derive(Event)]
pub struct UpdateGraph;

pub fn build_graph(_on: On<UpdateGraph>, obstacles: Query<&Obstacle>, mut commands: Commands) {
    let map = vec![[-100., -100.], [100., -100.], [100., 100.], [-100., 100.]];
    let obstacles = obstacles.iter().map(|o| o.0.clone());

    let contour = iter::once(map).chain(obstacles).collect::<Vec<_>>();

    let triangulation = contour
        .triangulate_as::<i32>()
        .into_delaunay()
        .to_triangulation::<usize>();

    let mut graph = UnGraph::new_undirected();
    let mut triangles = vec![];

    let (triangle_idxs, _) = triangulation.indices.as_chunks::<3>();

    for &idxs in triangle_idxs {
        let points = idxs.map(|idx| Vec2::from(triangulation.points[idx]));

        let nodes = points.map(|pos| {
            let maybe_node = graph.node_indices().find(|&idx| graph[idx] == pos);

            maybe_node.unwrap_or_else(|| graph.add_node(pos))
        });

        triangles.push(nodes);

        let sides = nodes
            .into_iter()
            .array_combinations::<2>()
            .collect::<Vec<_>>();

        for [a, b] in sides {
            let dist = Vec2::distance(graph[a], graph[b]);

            graph.add_edge(a, b, dist);
        }
    }

    commands.insert_resource(Graph(graph));
    commands.insert_resource(Triangles(triangles));
}
