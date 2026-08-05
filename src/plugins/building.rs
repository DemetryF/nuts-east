use {crate::plugins::ground_movement::Obstacle, bevy::prelude::*};

pub struct BuildingPlugin;

impl Plugin for BuildingPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, update_obstacle);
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
                .map(|v| v.xz().to_array())
                .collect(),
        ));
    }
}
