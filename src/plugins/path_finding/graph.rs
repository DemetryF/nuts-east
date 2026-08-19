use {
    crate::plugins::{Forest, Obstacle, Plane},
    bevy::prelude::*,
    i_triangle::{
        float::triangulator::Triangulator, i_overlay::core::overlay::IntOverlayOptions,
        int::validation::Validation,
    },
    itertools::{Itertools, chain},
    petgraph::graph::{NodeIndex, UnGraph},
    std::{array, iter},
};

const FOREST_POINT_SPACING: f32 = 20.;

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

#[derive(Component, Default, Clone)]
pub struct VisualLine;

pub fn build_graph(
    _on: On<UpdateGraph>,
    plane: Single<&Plane>,
    obstacles: Query<&Obstacle>,
    forests: Query<&Forest>,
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
        (o.0.clone().0.into_iter())
            .map(|point| point.to_array())
            .collect()
    });

    let forests = forests.iter().map(|f| {
        (f.0.clone().0.into_iter())
            .circular_array_windows::<2>()
            .flat_map(|[start, end]| {
                let dist = end - start;
                let len = dist.length();
                let dir = dist.normalize();

                let count = (len / FOREST_POINT_SPACING).ceil() as usize;
                let spacing = len / count as f32;

                (0..count).map(move |i| start + dir * (spacing * i as f32))
            })
            .map(|v| v.to_array())
            .collect()
    });

    let contour = chain!(iter::once(plane_points), obstacles, forests.clone()).collect::<Vec<_>>();
    let forests_contour = forests.collect();

    let mut graph = UnGraph::new_undirected();
    let mut triangles = vec![];

    let mut triangulator = {
        let validation = Validation {
            options: IntOverlayOptions::keep_all_points(),
            ..Default::default()
        };

        let max_points_count = 1 << 10;

        let solver = Default::default();

        let mut tr = Triangulator::<usize, i32>::new(max_points_count, validation, solver);

        tr.earcut(true);
        tr.delaunay(true);

        tr
    };

    for contour in [contour, forests_contour] {
        let triangulation = triangulator.triangulate(&contour);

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
    }

    commands.insert_resource(Graph(graph));
    commands.insert_resource(Triangles(triangles));
}
