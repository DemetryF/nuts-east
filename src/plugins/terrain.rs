mod line_of_sight;

use {
    crate::{plugins::UpdateGraph, utils::Polygon},
    bevy::prelude::*,
};

pub use line_of_sight::{LineOfSight, TerrainKind};

const TREES_PER_AREA: f32 = 1. / 12.;

pub struct TerrainPlugin;

impl Plugin for TerrainPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, update_obstacle)
            .add_observer(trigger_update_graph_obstacle)
            .add_observer(trigger_update_graph_forest)
            .add_observer(fill_forest);
    }
}

/// Base plane of the map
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

        commands.entity(id).insert(Obstacle(Polygon(
            local_points
                .into_iter()
                .map(|v| v.extend(0.).xzy())
                .map(|v| transform.translation() + transform.rotation() * v)
                .map(|v| v.xz())
                .collect(),
        )));
    }
}

/// Terrain obstacle
/// The points must be provided in CW order
#[derive(Component, Deref, DerefMut)]
#[component(immutable)]
pub struct Obstacle(pub Polygon);

fn trigger_update_graph_obstacle(_: On<Insert, Obstacle>, mut commands: Commands) {
    commands.trigger(UpdateGraph);
}

/// Forest
/// Trees are automatically spawned in the area
/// The points must be provided in CW order
#[derive(Component, Default, Clone)]
pub struct Forest(pub Polygon);

impl Forest {
    pub fn new(points: Vec<Vec2>) -> Forest {
        Self(Polygon(points))
    }
}

fn trigger_update_graph_forest(_: On<Insert, Forest>, mut commands: Commands) {
    commands.trigger(UpdateGraph);
}

fn fill_forest(event: On<Insert, Forest>, forest: Query<&Forest>, mut commands: Commands) {
    let forest = forest.get(event.event_target()).unwrap();

    let area = forest.0.area();
    let points = (area.floor() * TREES_PER_AREA) as usize;

    for point in forest.0.sample_points(points) {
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
