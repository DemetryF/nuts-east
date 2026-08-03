use bevy::{input::mouse::AccumulatedMouseMotion, prelude::*};

const MOVEMENT_SPEED: f32 = 5.;
const ZOOM_SPEED: f32 = 1.;
const ROTATE_SPEED: f32 = 0.005;
const ROTATE_SMOOTHNESS: f32 = 20.0;

pub struct CameraMovementPlugin;

impl Plugin for CameraMovementPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (walk, rotate)).add_observer(zoom);
    }
}

fn walk(
    mut transform: Single<&mut Transform, With<Camera3d>>,
    input: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
) {
    let forward_dir = (transform.rotation * Vec3::Z).with_y(0.).normalize();
    let side_dir = (transform.rotation * Vec3::X).normalize();

    let side = {
        if input.pressed(KeyCode::KeyA) {
            -1.
        } else if input.pressed(KeyCode::KeyD) {
            1.
        } else {
            0.
        }
    };

    let forward = {
        if input.pressed(KeyCode::KeyS) {
            1.
        } else if input.pressed(KeyCode::KeyW) {
            -1.
        } else {
            0.
        }
    };

    transform.translation +=
        (forward_dir * forward + side_dir * side) * MOVEMENT_SPEED * time.delta_secs();
}

fn zoom(event: On<Pointer<Scroll>>, mut transform: Single<&mut Transform, With<Camera3d>>) {
    let forward = (transform.rotation * Vec3::Z).normalize();

    transform.translation += forward * ZOOM_SPEED * -event.y;
}

#[derive(Component, Default, Clone)]
pub struct LookTarget(Quat);

fn rotate(
    query: Single<(&mut Transform, &mut LookTarget)>,
    mouse_motion: Res<AccumulatedMouseMotion>,
    mouse_but: Res<ButtonInput<MouseButton>>,
    time: Res<Time>,
) {
    if mouse_but.pressed(MouseButton::Middle) {
        let (mut transform, mut target) = query.into_inner();

        target.0 = Quat::from_axis_angle(Vec3::Y, -mouse_motion.delta.x * ROTATE_SPEED) * target.0;
        target.0 *= Quat::from_rotation_x(-mouse_motion.delta.y * ROTATE_SPEED);

        let t = 1.0 - (-ROTATE_SMOOTHNESS * time.delta_secs()).exp();
        transform.rotation = transform.rotation.slerp(target.0, t);
    }
}
