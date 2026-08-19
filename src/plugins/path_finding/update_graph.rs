use {
    crate::plugins::{Obstacle, Plane},
    bevy::prelude::*,
    i_triangle::float::triangulatable::Triangulatable,
    itertools::Itertools,
    petgraph::graph::{NodeIndex, UnGraph},
    std::{array, iter},
};

#[derive(Resource, Deref, DerefMut, Default)]
pub struct Graph(pub UnGraph<Vec2, f32>);

#[derive(Resource, Deref, DerefMut)]
pub struct Triangles(pub Vec<Triangle>);

#[derive(Clone, Copy)]
pub struct Triangle {
    pub indices: [NodeIndex; 3],
    pub points: [Vec2; 3],
}

impl Triangle {
    pub fn contains(self, point: Vec2) -> bool {
        self.sides().iter().all(|&[start, end]| {
            let a = end - start;
            let b = point - start;

            let cross = a.x * b.y - a.y * b.x;

            cross >= 0.
        })
    }

    pub fn sides(self) -> [[Vec2; 2]; 3] {
        [
            [self.points[0], self.points[1]],
            [self.points[1], self.points[2]],
            [self.points[2], self.points[0]],
        ]
    }

    pub fn points_indices(self) -> [(NodeIndex, Vec2); 3] {
        array::from_fn(|i| (self.indices[i], self.points[i]))
    }
}

#[derive(Event)]
pub struct UpdateGraph;

pub fn trigger_update_graph(_: On<Insert, Obstacle>, mut commands: Commands) {
    commands.trigger(UpdateGraph);
}

#[derive(Component, Default, Clone)]
pub struct VisualLine;

pub fn build_graph(
    _on: On<UpdateGraph>,
    plane: Single<&Plane>,
    obstacles: Query<&Obstacle>,
    visual: Query<Entity, With<VisualLine>>,
    mut commands: Commands,
) {
    for visual in visual {
        commands.entity(visual).despawn();
    }

    let plane_points = {
        let half_size = plane.into_inner().size / 2.;

        vec![
            [-half_size.x, -half_size.y],
            [half_size.x, -half_size.y],
            [half_size.x, half_size.y],
            [-half_size.x, half_size.y],
        ]
    };

    let obstacles = obstacles.iter().map(|o| {
        (o.0.0.clone())
            .into_iter()
            .map(|point| point.to_array())
            .collect()
    });

    let contour = Iterator::chain(iter::once(plane_points), obstacles).collect::<Vec<_>>();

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

        triangles.push(Triangle {
            points,
            indices: nodes,
        });

        let sides = nodes
            .into_iter()
            .array_combinations::<2>()
            .collect::<Vec<_>>();

        for [a, b] in sides {
            let dist = Vec2::distance(graph[a], graph[b]);

            graph.add_edge(a, b, dist);

            let vertices = [graph[a], graph[b]].map(|v| v.extend(0.).xzy());

            commands.spawn_scene(bsn! {
                Mesh3d(asset_value(Segment3d { vertices }))
                MeshMaterial3d<StandardMaterial>(asset_value(Color::WHITE))
                VisualLine
            });
        }
    }

    commands.insert_resource(Graph(graph));
    commands.insert_resource(Triangles(triangles));
}
