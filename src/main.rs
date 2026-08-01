use bevy::prelude::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                turn_turret_test,
                turn_turret,
                fighter_missiles_vis,
                fighter_missiles_test,
            ),
        )
        .run();
}

#[derive(SceneComponent, Clone, Default)]
#[require(TurretAngle)]
pub struct Tank;

impl Tank {
    pub fn scene() -> impl Scene {
        bsn! {
            WorldAssetRoot("models/tank.glb")
        }
    }
}

#[derive(SceneComponent, Clone, Default)]
#[require(FighterMissiles)]
pub struct Fighter;

impl Fighter {
    pub fn scene() -> impl Scene {
        bsn! {
            WorldAssetRoot("models/fighter.glb")
        }
    }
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

    commands.spawn((Tank, Transform::from_xyz(3., 0., 0.)));
    commands.spawn((Tank, Transform::from_xyz(-3., 0., 0.)));
    commands.spawn((Fighter, Transform::from_xyz(3., 5., 0.)));
    commands.spawn((Fighter, Transform::from_xyz(-3., 5., 0.)));
}

#[derive(Component, Default, Deref)]
pub struct TurretAngle(pub f32);

fn turn_turret_test(angles: Query<&mut TurretAngle>, time: Res<Time>) {
    for mut angle in angles {
        angle.0 += time.delta_secs();
    }
}

fn turn_turret(
    angle: Query<(Entity, &TurretAngle), Changed<TurretAngle>>,
    children: Query<&Children>,
    mut turrets: Query<(&Name, &mut Transform)>,
) {
    for (id, angle) in angle {
        for id in children.iter_descendants(id) {
            let Ok((name, mut transform)) = turrets.get_mut(id) else {
                continue;
            };

            if name != &Name::new("turret") {
                continue;
            }

            transform.rotation = Quat::from_rotation_y(angle.0);
        }
    }
}

#[derive(Component, Deref)]
pub struct FighterMissiles([bool; 4]);

impl Default for FighterMissiles {
    fn default() -> Self {
        Self([true; 4])
    }
}

fn fighter_missiles_test(missiles: Query<&mut FighterMissiles, Changed<FighterMissiles>>) {
    for mut missiles in missiles {
        missiles.0[1] = false;
    }
}

fn fighter_missiles_vis(
    missiles_state: Query<(Entity, &FighterMissiles), Changed<FighterMissiles>>,
    children: Query<&Children>,
    mut missiles: Query<(&Name, &mut Visibility)>,
) {
    for (id, fighter_missiles) in missiles_state {
        for id in children.iter_descendants(id) {
            let Ok((name, mut visibility)) = missiles.get_mut(id) else {
                continue;
            };

            let idx = {
                match name.as_str() {
                    "left2" => 0,
                    "left1" => 1,
                    "right1" => 2,
                    "right2" => 3,
                    _ => continue,
                }
            };

            *visibility = {
                if fighter_missiles[idx] {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                }
            };
        }
    }
}
