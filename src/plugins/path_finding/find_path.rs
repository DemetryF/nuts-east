use {
    super::{BuildPath, Graph, MovingOrder},
    bevy::prelude::*,
    petgraph::graph::NodeIndex,
    std::{
        cmp,
        collections::{BinaryHeap, HashMap, HashSet},
    },
};

pub fn find_path(event: On<MovingOrder>, graph: Res<Graph>, mut commands: Commands) {
    let min_distance = event.from.distance(event.to);
    let cvt = |dist| (dist * 1000.) as u64;

    let start_idx = graph
        .node_indices()
        .find(|&idx| graph[idx].contains(event.from))
        .unwrap();

    let end_idx = graph
        .node_indices()
        .find(|&idx| graph[idx].contains(event.to))
        .unwrap();

    let mut queue = BinaryHeap::new();
    let mut visited = HashSet::new();
    let mut g_scores = HashMap::new();
    let mut parent = HashMap::new();

    #[derive(PartialEq, Eq)]
    struct QueueEl(NodeIndex, u64);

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

    queue.push(QueueEl(start_idx, cvt(min_distance)));

    g_scores.insert(start_idx, 0.);

    while let Some(QueueEl(current, _)) = queue.pop() {
        if current == end_idx {
            break;
        }

        visited.insert(current);

        for neighbor in graph.0.neighbors(current) {
            let edge = (graph.0)
                .edges_connecting(current, neighbor)
                .next()
                .unwrap()
                .weight();

            if edge.width() < 2.5 {
                continue;
            }

            let g_score = g_scores[&current] + edge.dist;

            if g_scores.get(&neighbor).is_none_or(|&score| g_score < score) {
                g_scores.insert(neighbor, g_score);
                parent.insert(neighbor, current);

                let h_score = graph[neighbor].center().distance(event.to);

                queue.push(QueueEl(neighbor, cvt(g_score + h_score)));
            }
        }

        if let Some(mut current) = parent.get(&end_idx).copied() {
            let mut channel = vec![end_idx];

            while current != start_idx {
                channel.push(current);
                current = parent[&current];
            }

            commands
                .entity(event.event_target())
                .trigger(|id| BuildPath {
                    id,
                    channel,
                    to: event.to,
                    from: event.from,
                });

            return;
        }
    }
}
