use {
    super::{Graph, Triangles},
    bevy::{
        platform::collections::{HashMap, HashSet},
        prelude::*,
    },
    petgraph::graph::NodeIndex,
    std::{cmp, collections::BinaryHeap},
};

#[derive(EntityEvent)]
pub struct FindPath {
    #[event_target]
    pub entity: Entity,
    pub from: Vec2,
    pub to: Vec2,
}

pub fn find_path(
    event: On<FindPath>,
    graph: Res<Graph>,
    triangles: Res<Triangles>,
    mut commands: Commands,
) {
    let &start_triangle = triangles
        .iter()
        .find(|triangle| triangle.contains(event.from))
        .unwrap();

    let &end_triangle = triangles
        .iter()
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

        for neighbour in graph.neighbors(current) {
            let &dist = (graph.edges_connecting(neighbour, current))
                .next()
                .unwrap()
                .weight();

            let g_score = g_scores[&current] + dist;

            if g_scores
                .get(&neighbour)
                .is_none_or(|&score| g_score < score)
            {
                g_scores.insert(neighbour, g_score);
                parent.insert(neighbour, current);

                let h_score = Vec2::distance(graph[current], event.to);

                // check los

                queue.push(QueueEl::new(neighbour, g_score + h_score));
            }
        }

        let maybe_dst = end_triangle.indices.iter().find_map(|idx| parent.get(idx));

        if let Some(&current) = maybe_dst {
            let mut current = current;

            let mut path = vec![event.to, graph[current]];

            while let Some(&child) = parent.get(&current) {
                current = child;
                path.push(graph[child]);
            }

            path.push(event.from)
        }
    }

    // insert resource
}

#[derive(PartialEq, Eq, Clone, Copy)]
struct QueueEl(NodeIndex, u32);

impl QueueEl {
    pub fn new(idx: NodeIndex, value: f32) -> Self {
        Self(idx, (value * 1000.) as u32)
    }

    pub fn idx(&self) -> NodeIndex {
        self.0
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
