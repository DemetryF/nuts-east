pub mod plugins;
mod utils;

use {
    crate::plugins::{terrain::TerrainPlugin, *},
    bevy::prelude::*,
};

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins,
            FighterPlugin,
            TankPlugin,
            TerrainPlugin,
            CameraMovementPlugin,
            PathFindingPlugin,
            GroundMovementPlugin,
        ))
        .add_systems(Startup, setup_scene.spawn())
        .add_systems(Update, test_pathfinding)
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
            template_value(Transform::from_xyz(12., 40., 12.).looking_at(Vec3::ZERO, Dir3::Y))
        ),
        (@Plane { @width: 200., @height: 200. }),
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

        // (@Building transform(-7., 0., 5., 90.)),
        (@Building transform(-7., 0., 25., 90.)),
        (@Building transform(-7., 0., 45., 90.)),
        (@Building transform(-7., 0., 65., 90.)),

        (@Building transform(45., 0., 15., -45.)),
        (@Building transform(59., 0., 29., -45.)),
        (@Building transform(73., 0., 43., -45.)),

        (@Building transform(25., 0., 15., -45.)),
        (@Building transform(39., 0., 29., -45.)),

        (Forest::new(vec![
            vec2(40., 60.),
            vec2(40., 70.),
            vec2(40., 80.),
            vec2(80., 80.),
            vec2(80., 60.),
        ])),

        (Forest::new(vec![
            vec2(-90., -70.),
            vec2(-90., -30.),
            vec2(90., -30.),
            vec2(90., -70.),
        ])),

        (@Tank Transform::from_xyz(90., 0., 90.)),
    ]
}

fn test_pathfinding(
    tank: Single<(Entity, &Transform), With<Tank>>,
    time: Res<Time>,
    mut ordered: Local<bool>,
    mut commands: Commands,
) {
    if time.elapsed_secs() < 2. || *ordered {
        return;
    }

    *ordered = true;

    let (id, transform) = tank.into_inner();

    let from = transform.translation.xz();
    let to = Vec2::new(-90., -90.);

    commands.trigger(MovingOrder { id, from, to })
}
