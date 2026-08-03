mod fighter;
mod tank;

use bevy::prelude::*;

use crate::{fighter::*, tank::*};

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, FighterPlugin, TankPlugin))
        .add_systems(Startup, (setup, setup_scene.spawn()))
        .add_systems(Update, (turn_turret_test, fighter_missiles_test))
        .run();
}

fn setup_scene() -> impl SceneList {
    bsn_list![(
        #Terrain
        Mesh3d(asset_value(Plane3d::new(Vec3::Y, Vec2::new(500., 500.))))
        MeshMaterial3d::<StandardMaterial>(asset_value(Color::linear_rgb(0.31, 0.67, 0.17)))
    )]
}

fn setup(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(12., 12., 12.).looking_at(Vec3::ZERO, Dir3::Y),
    ));

    commands.spawn((
        DirectionalLight {
            illuminance: 5000.0,
            ..default()
        },
        Transform::from_xyz(5.0, 10.0, 5.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    commands
        .spawn_scene(bsn! { @Tank })
        .insert(Transform::from_xyz(3., 0., 0.));
    commands
        .spawn_scene(bsn! { @Tank })
        .insert(Transform::from_xyz(-3., 0., 0.));

    commands
        .spawn_scene(bsn! { @Fighter })
        .insert(Transform::from_xyz(3., 5., 0.));

    commands
        .spawn_scene(bsn! { @Fighter })
        .insert(Transform::from_xyz(-3., 5., 0.));
}

fn turn_turret_test(angles: Query<&mut TurretAngle>, time: Res<Time>) {
    for mut angle in angles {
        angle.0 += time.delta_secs();
    }
}

fn fighter_missiles_test(missiles: Query<&mut FighterMissiles, Changed<FighterMissiles>>) {
    for mut missiles in missiles {
        missiles.0[1] = false;
    }
}
