use {
    super::{BuildPath, Graph, Side, Waypoint, Waypoints},
    bevy::prelude::*,
    itertools::{Itertools, chain},
    std::iter,
};

pub fn build_path(event: On<BuildPath>, graph: Res<Graph>, mut commands: Commands) {
    let mut path = vec![event.from];

    let portals: Vec<_> = {
        let triangles = event.channel.iter().copied().rev();

        let end = iter::once(Portal::point(event.to));
        let start = iter::once(Portal::point(event.from));

        let portals = {
            triangles.array_windows::<2>().map(|[src, dst]| {
                let edge = graph.edges_connecting(src, dst).next().unwrap().weight();
                let side = Side(edge.side);

                let src = graph[src];
                let side = src.sides()[src.side_idx(side)].0;

                Portal {
                    left: side[1],
                    right: side[0],
                }
            })
        };

        chain!(start, portals, end).collect()
    };

    let mut left = event.from;
    let mut left_idx = 0;
    let mut right = event.from;
    let mut right_idx = 0;

    let mut portal_idx = 0;

    while portal_idx < portals.len() {
        let portal = portals[portal_idx];

        let &apex = path.last().unwrap();

        if cross(apex, right, portal.right) >= 0. {
            if apex == right || cross(apex, left, portal.right) < 0. {
                right = portal.right;
                right_idx = portal_idx;
            } else {
                if left != apex {
                    path.push(left);
                }
                portal_idx = left_idx + 1;
                right_idx = left_idx;
                right = left;
                continue;
            }
        }

        if cross(apex, left, portal.left) <= 0. {
            if apex == left || cross(apex, right, portal.left) > 0. {
                left = portal.left;
                left_idx = portal_idx;
            } else {
                if right != apex {
                    path.push(right);
                }
                portal_idx = right_idx + 1;
                left_idx = right_idx;
                left = right;
                continue;
            }
        }

        portal_idx += 1;
    }

    for &vertices in path.array_windows() {
        let vertices = vertices.map(|v| v.extend(2.).xzy());

        commands.spawn_scene(bsn! {
            Mesh3d(asset_value(Segment3d { vertices }))
            MeshMaterial3d<StandardMaterial>(asset_value(Color::BLACK))
        });
    }

    let first = Waypoint::new(path.first().copied().unwrap());
    let last = Waypoint::new(path.last().copied().unwrap());

    println!("path length: {}", path.len());

    let inter =
        path.into_iter()
            .rev()
            .array_windows::<3>()
            .enumerate()
            .map(|(i, [prev, curr, next])| {
                let normal = ((curr - prev).normalize() + (curr - next).normalize()).normalize();

                println!("{i} {}", curr);
                println!(
                    "{i} {}",
                    ((curr - prev).normalize() + (curr - next).normalize()).normalize()
                );

                Waypoint::with_normal(curr, normal)
            });

    let path: Vec<_> = chain!(iter::once(last), inter, iter::once(first)).collect();

    println!("path length: {}", path.len());

    commands.entity(event.id).insert(Waypoints(path));
}

fn cross(a: Vec2, b: Vec2, c: Vec2) -> f32 {
    (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
}

#[derive(Clone, Copy)]
struct Portal {
    pub left: Vec2,
    pub right: Vec2,
}

impl Portal {
    pub fn point(p: Vec2) -> Self {
        Self { right: p, left: p }
    }
}
