mod plugins;

use {crate::plugins::*, bevy::prelude::*};

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins,
            FighterPlugin,
            TankPlugin,
            CameraMovementPlugin,
        ))
        .add_systems(Startup, setup_scene.spawn())
        .add_systems(Update, (turn_turret_test, fighter_missiles_test))
        .run();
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

fn setup_scene() -> impl SceneList {
    bsn_list![
        (
            Camera3d
            template_value(Transform::from_xyz(12., 12., 12.).looking_at(Vec3::ZERO, Dir3::Y))
            LookTarget
        ),
        (
            #Terrain
            Mesh3d(asset_value(Plane3d::new(Vec3::Y, Vec2::new(500., 500.))))
            MeshMaterial3d::<StandardMaterial>(asset_value(StandardMaterial {
                base_color: Color::linear_rgb(0., 0.87, 0.1),
                perceptual_roughness: 1.,
                ..Default::default()
            }))
        ),
        (
            #Light
            DirectionalLight {
                illuminance: 10_000.0,
                shadow_maps_enabled: true
            }
            template_value(Transform::from_xyz(5.0, 10.0, 5.0).looking_at(Vec3::ZERO, Vec3::Y))
        ),
        (
            @Tank
            Transform::from_xyz(3., 0., 0.)
        ),
        (
            @Tank
            Transform::from_xyz(-3., 0., 0.)
        ),
        (
            @Fighter
            Transform::from_xyz(3., 5., 0.)
        ),
        (
            @Fighter
            Transform::from_xyz(-3., 5., 0.)
        ),
        (
            @Building
            Transform::from_xyz(0., 0., -10.)
        ),
        (
            @Building
            Transform::from_xyz(25., 0., -10.)
        )
    ]
}

fn turn_turret_test(angles: Query<&mut TurretAngle>, time: Res<Time>) {
    for mut angle in angles {
        angle.0 += time.delta_secs();
    }
}

fn fighter_missiles_test(missiles: Query<&mut FighterMissiles>) {
    for mut missiles in missiles {
        missiles.0[0] = false;
    }
}
