use {
    super::{Graph, Triangles},
    crate::plugins::{MovingOrder, Obstacle, Path, path_finding::Waypoint},
    bevy::{
        ecs::system::SystemParam,
        platform::collections::{HashMap, HashSet},
        prelude::*,
    },
    petgraph::graph::NodeIndex,
    std::{cmp, collections::BinaryHeap},
};

pub fn find_path(
    event: On<MovingOrder>,
    graph: Res<Graph>,
    triangles: Res<Triangles>,
    los: LineOfSight,
    mut commands: Commands,
) {
    let &start_triangle = (triangles.iter())
        .find(|triangle| triangle.contains(event.from))
        .unwrap();

    let &end_triangle = (triangles.iter())
        .find(|triangle| triangle.contains(event.to))
        .unwrap();

    let mut queue = BinaryHeap::new();
    let mut visited = HashSet::new();
    let mut g_scores = HashMap::new();
    let mut parent = HashMap::new();

    for (idx, pos) in start_triangle.points_indices() {
        let to_dist = Vec2::distance(pos, event.to);
        let from_dist = Vec2::distance(pos, event.from);

        queue.push(QueueEl::new(idx, to_dist));
        g_scores.insert(idx, to_dist + from_dist);
    }

    while let Some(QueueEl(current, _)) = queue.pop() {
        if end_triangle.indices.contains(&current) {
            break;
        }

        visited.insert(current);

        for neighbor in graph.neighbors(current) {
            let neighbor_parent = {
                if let Some(&current_parent) = parent.get(&current)
                    && los.segment_los([graph[current_parent], graph[neighbor]])
                {
                    current_parent
                } else {
                    current
                }
            };

            let dist = Vec2::distance(graph[neighbor_parent], graph[neighbor]);

            let g_score = g_scores[&neighbor_parent] + dist;

            if g_scores.get(&neighbor).is_none_or(|&score| g_score < score) {
                g_scores.insert(neighbor, g_score);
                parent.insert(neighbor, neighbor_parent);

                // hueristic: distance to destination point
                let h_score = Vec2::distance(graph[neighbor], event.to);

                queue.push(QueueEl::new(neighbor, g_score + h_score));
            }
        }

        let maybe_dst = end_triangle.indices.iter().find_map(|idx| parent.get(idx));

        if let Some(&current) = maybe_dst {
            let mut path = vec![Waypoint::new(event.to)];

            let mut prev = event.to;
            let mut current = current;

            while let Some(&parent) = parent.get(&current) {
                let normal = normal(prev, graph[current], graph[parent]);

                path.push(Waypoint::with_normal(graph[current], normal));

                prev = graph[current];
                current = parent;
            }

            path.push(Waypoint::with_normal(
                graph[current],
                normal(prev, graph[current], event.to),
            ));

            path.push(Waypoint::new(event.from));

            commands.entity(event.event_target()).insert(Path(path));
        }
    }
}

fn normal(prev: Vec2, curr: Vec2, next: Vec2) -> Vec2 {
    ((curr - prev).normalize() + (curr - next).normalize()).normalize()
}

#[derive(PartialEq, Eq, Clone, Copy)]
struct QueueEl(NodeIndex, u32);

impl QueueEl {
    pub fn new(idx: NodeIndex, value: f32) -> Self {
        Self(idx, (value * 1000.) as u32)
    }
}

impl PartialOrd for QueueEl {
    fn partial_cmp(&self, other: &Self) -> Option<cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for QueueEl {
    fn cmp(&self, other: &Self) -> cmp::Ordering {
        other.1.cmp(&self.1)
    }
}

#[derive(SystemParam)]
pub struct LineOfSight<'w, 's> {
    obstacles: Query<'w, 's, &'static Obstacle>,
}

impl LineOfSight<'_, '_> {
    pub fn segment_los(&self, segment: [Vec2; 2]) -> bool {
        (self.obstacles.into_iter())
            .flat_map(|obstacle| obstacle.sides())
            .all(|side| !Self::segments_intersection([side, segment]))
    }

    pub fn segments_intersection(segments: [[Vec2; 2]; 2]) -> bool {
        Self::on_different_sides(segments[0], segments[1])
            && Self::on_different_sides(segments[1], segments[0])
    }

    pub fn on_different_sides(segment: [Vec2; 2], other: [Vec2; 2]) -> bool {
        let orientations = other.map(|point| Self::orientation(segment, point));

        orientations.contains(&-1.) && orientations.contains(&1.)
    }

    pub fn orientation(segment: [Vec2; 2], point: Vec2) -> f32 {
        Self::cross(segment[0], segment[1], point).signum()
    }

    pub fn cross(a: Vec2, b: Vec2, c: Vec2) -> f32 {
        (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
    }
}
