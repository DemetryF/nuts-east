use {
    crate::plugins::{AbsMaxSpeed, AngularSpeed},
    bevy::prelude::*,
    std::f32::consts::PI,
};

pub struct TankPlugin;

impl Plugin for TankPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, turn_turret);
    }
}

#[derive(SceneComponent, Clone, Default)]
#[require(
    TurretAngle,
    AbsMaxSpeed(8.),
    AngularSpeed(2. * PI / 3.)
)]
pub struct Tank;

impl Tank {
    pub fn scene() -> impl Scene {
        bsn! {
            WorldAssetRoot({ GltfAssetLabel::Scene(0).from_asset("models/tank.glb") })
        }
    }
}

#[derive(Component, Default, Deref)]
pub struct TurretAngle(pub f32);

pub fn turn_turret(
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
