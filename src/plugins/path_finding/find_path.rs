use {
    super::{Graph, Triangles, Waypoint},
    crate::plugins::{LineOfSight, MovingOrder, Path, TerrainKind},
    bevy::{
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

    let mut queue = BinaryHeap::new();
    let mut visited = HashSet::new();
    let mut g_scores = HashMap::new();
    let mut parent = HashMap::new();

    for (idx, pos) in start_triangle.points_indices() {
        let to_dist = Vec2::distance(pos, event.to);
        let from_dist = Vec2::distance(pos, event.from);

        queue.push(QueueEl::new(idx, from_dist + to_dist));
        g_scores.insert(idx, from_dist);
    }

    while let Some(QueueEl(current, _)) = queue.pop() {
        visited.insert(current);

        for neighbor in graph.neighbors(current) {
            let neighbor_parent = {
                if let Some(&current_parent) = parent.get(&current)
                    && los.terrain_segment([graph[current_parent], graph[neighbor]])
                {
                    current_parent
                } else {
                    current
                }
            };

            let factor = match los.segment_terrain([graph[neighbor_parent], graph[neighbor]]) {
                TerrainKind::Rough => 1.,
                TerrainKind::Forest => 2.,
            };

            let dist = factor * Vec2::distance(graph[neighbor_parent], graph[neighbor]);

            let g_score = g_scores[&neighbor_parent] + dist;

            if g_scores.get(&neighbor).is_none_or(|&score| g_score < score) {
                g_scores.insert(neighbor, g_score);
                parent.insert(neighbor, neighbor_parent);

                // hueristic: distance to destination point
                let h_score = Vec2::distance(graph[neighbor], event.to);

                queue.push(QueueEl::new(neighbor, g_score + h_score));
            }
        }

        if los.terrain_segment([event.to, graph[current]]) {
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
                normal(prev, graph[current], event.from),
            ));

            path.push(Waypoint::new(event.from));

            commands.entity(event.event_target()).insert(Path(path));

            return;
        }
    }
}

fn normal(prev: Vec2, curr: Vec2, next: Vec2) -> Vec2 {
    ((curr - prev).normalize() + (curr - next).normalize()).normalize_or_zero()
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
