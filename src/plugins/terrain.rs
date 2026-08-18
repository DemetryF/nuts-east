mod line_of_sight;

use {
    bevy::prelude::*,
    std::iter::{self, chain},
};

pub use line_of_sight::LineOfSight;

pub struct TerrainPlugin;

impl Plugin for TerrainPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, update_obstacle)
            .add_observer(fill_forest);
    }
}

#[derive(SceneComponent, Default, Clone)]
#[scene(PlaneSize)]
pub struct Plane {
    pub size: Vec2,
}

#[derive(Default)]
pub struct PlaneSize {
    pub width: f32,
    pub height: f32,
}

impl Plane {
    pub fn scene(size: PlaneSize) -> impl Scene {
        let size = Vec2::new(size.width, size.height);

        bsn! {
            Plane { size }
            Mesh3d(asset_value(Plane3d::new(Vec3::Y, size / 2.)))
            MeshMaterial3d::<StandardMaterial>(asset_value(StandardMaterial {
                base_color: Color::linear_rgb(0., 0.87, 0.1),
                perceptual_roughness: 1.,
                ..Default::default()
            }))
        }
    }
}

#[derive(SceneComponent, Clone, Default)]
pub struct Building;

impl Building {
    pub fn scene() -> impl Scene {
        bsn! {
            WorldAssetRoot({ GltfAssetLabel::Scene(0).from_asset("models/building.glb") })
        }
    }
}

fn update_obstacle(
    buildings: Query<(Entity, &Building, &GlobalTransform), Without<Obstacle>>,
    mut commands: Commands,
) {
    for (id, _, transform) in buildings {
        let size = Vec2::new(20., 6.);

        let dx = size.x / 2.;
        let dy = size.y / 2.;

        let local_points = [
            Vec2::new(-dx, -dy),
            Vec2::new(-dx, dy),
            Vec2::new(dx, dy),
            Vec2::new(dx, -dy),
        ];

        commands.entity(id).insert(Obstacle(
            local_points
                .into_iter()
                .map(|v| v.extend(0.).xzy())
                .map(|v| transform.translation() + transform.rotation() * v)
                .map(|v| v.xz())
                .collect(),
        ));
    }
}

/// Terrain obstacle
/// The points must be provided in CW order
#[derive(Component, Deref, DerefMut)]
#[component(immutable)]
pub struct Obstacle(pub Vec<Vec2>);

impl Obstacle {
    pub fn sides(&self) -> impl Iterator<Item = [Vec2; 2]> {
        let sides = self.array_windows().copied();

        let last_side = [
            self.last().copied().unwrap(),
            self.first().copied().unwrap(),
        ];

        chain(sides, iter::once(last_side))
    }
}

#[derive(Component, Default, Clone)]
pub struct Forest(pub Polygon);

impl Forest {
    pub fn new(points: Vec<Vec2>) -> Forest {
        Self(Polygon(points))
    }
}

fn fill_forest(event: On<Insert, Forest>, forest: Query<&Forest>, mut commands: Commands) {
    let forest = forest.get(event.event_target()).unwrap();

    let area = forest.0.area();
    let points = (area.floor() / 12.) as usize;

    for point in forest.0.random_points_in(points) {
        commands.spawn_scene(bsn! {
            @Tree
            Transform::from_xyz(point.x, 0., point.y)
        });
    }
}

#[derive(SceneComponent, Clone, Default)]
pub struct Tree;

impl Tree {
    pub fn scene() -> impl Scene {
        bsn! {
            WorldAssetRoot({ GltfAssetLabel::Scene(0).from_asset("models/tree.glb") })
        }
    }
}

#[derive(Default, Clone)]
pub struct Polygon(pub Vec<Vec2>);

impl Polygon {
    pub fn area(&self) -> f32 {
        let mut area = 0.;

        for [curr, next] in self.sides() {
            area += curr.x * next.y - next.x * curr.y;
        }

        area.abs()
    }

    pub fn random_points_in(&self, count: usize) -> impl Iterator<Item = Vec2> {
        let (min, max) = self.bounding_box();
        let mut points = 0;

        iter::from_fn(move || {
            if points == count {
                return None;
            }

            loop {
                let random_point = Vec2::new(
                    rand::random_range(min.x..max.x),
                    rand::random_range(min.y..max.y),
                );

                if self.contains(random_point) {
                    points += 1;

                    return Some(random_point);
                }
            }
        })
    }

    pub fn bounding_box(&self) -> (Vec2, Vec2) {
        let (min_x, min_y, max_x, max_y) = self.0.iter().copied().fold(
            (0f32, 0f32, 0f32, 0f32),
            |(min_x, min_y, max_x, max_y), p| {
                (
                    min_x.min(p.x),
                    min_y.min(p.y),
                    max_x.max(p.x),
                    max_y.max(p.y),
                )
            },
        );

        (Vec2::new(min_x, min_y), Vec2::new(max_x, max_y))
    }

    pub fn contains(&self, point: Vec2) -> bool {
        let intersections = self
            .sides()
            .map(|side| {
                let ys = side.map(|v| v.y);

                if ys.iter().all(|&y| y < point.y) || ys.iter().all(|&y| y > point.y) {
                    return 0;
                }

                if ys[0] == ys[1] {
                    return 0;
                }

                let dir = (side[1] - side[0]).normalize();
                let tan = dir.x / dir.y;

                let x = side[0].x + tan * (point.y - side[0].y);

                if x < point.x {
                    1
                } else {
                    0
                }
            })
            .sum::<usize>();

        intersections % 2 == 1
    }

    pub fn sides(&self) -> impl Iterator<Item = [Vec2; 2]> {
        let sides = self.0.array_windows().copied();

        let last_side = [
            self.0.last().copied().unwrap(),
            self.0.first().copied().unwrap(),
        ];

        chain(sides, iter::once(last_side))
    }
}
