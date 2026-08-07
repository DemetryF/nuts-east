pub mod plugins;

use {
    crate::plugins::{building::BuildingPlugin, *},
    bevy::prelude::*,
};

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins,
            FighterPlugin,
            TankPlugin,
            CameraMovementPlugin,
            BuildingPlugin,
            GroundMovementPlugin,
        ))
        .add_systems(Startup, setup_scene.spawn())
        .init_resource::<MovingOrdered>()
        .add_systems(
            Update,
            (turn_turret_test, fighter_missiles_test, test_pathfinding),
        )
        .run();
}

fn setup_scene() -> impl SceneList {
    let transform = |x: f32, y: f32, z: f32, angle: f32| {
        template_value(
            Transform::from_xyz(x, y, z).with_rotation(Quat::from_rotation_y(angle.to_radians())),
        )
    };

    bsn_list![
        (
            Camera3d
            template_value(Transform::from_xyz(12., 12., 12.).looking_at(Vec3::ZERO, Dir3::Y))
            LookTarget
        ),
        (
            #Terrain
            Mesh3d(asset_value(Plane3d::new(Vec3::Y, Vec2::new(100., 100.))))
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

        (@Building transform(6., 0., -6., 0.)),
        (@Building transform(26., 0., -6., 0.)),
        (@Building transform(46., 0., -6., 0.)),
        (@Building transform(71., 0., -6., 0.)),

        (@Building transform(-7., 0., 5., 90.)),
        (@Building transform(-7., 0., 25., 90.)),
        (@Building transform(-7., 0., 45., 90.)),
        (@Building transform(-7., 0., 65., 90.)),

        (@Building transform(45., 0., 15., -45.)),
        (@Building transform(59., 0., 29., -45.)),
        (@Building transform(73., 0., 43., -45.)),

        (@Building transform(25., 0., 15., -45.)),
        (@Building transform(39., 0., 29., -45.)),
        (
            @Tank
            Transform::from_xyz(3., 0., -15.)
        ),
        // (
        //     @Tank
        //     Transform::from_xyz(35., 0., 40.)
        // ),
    ]
}

fn turn_turret_test(angles: Query<&mut TurretAngle>, time: Res<Time>) {
    for mut angle in angles {
        angle.0 += time.delta_secs();
    }
}

#[derive(Resource, Default)]
struct MovingOrdered(bool);

fn test_pathfinding(
    tank: Single<(Entity, &Transform), With<Tank>>,
    mut huita: ResMut<MovingOrdered>,
    mut commands: Commands,
) {
    if huita.0 {
        return;
    }

    huita.0 = true;

    let (id, transform) = tank.into_inner();

    let from = transform.translation.xz();
    let to = Vec2::new(35., 40.);

    commands.trigger(MovingOrder { id, from, to })
}

fn fighter_missiles_test(missiles: Query<&mut FighterMissiles>) {
    for mut missiles in missiles {
        missiles.0[0] = false;
    }
}
