mod line_of_sight;

use {
    bevy::prelude::*,
    std::iter::{self, chain},
};

pub use line_of_sight::LineOfSight;

pub struct TerrainPlugin;

impl Plugin for TerrainPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, update_obstacle);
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
                .map(|v| transform.rotation() * v.extend(0.).xzy())
                .map(|v| transform.translation() + v)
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
        let sides = self.0.array_windows().copied();

        let last_side = [
            self.last().copied().unwrap(),
            self.first().copied().unwrap(),
        ];

        chain(sides, iter::once(last_side))
    }
}
