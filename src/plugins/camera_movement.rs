use bevy::{input::mouse::AccumulatedMouseMotion, prelude::*};

const MOVEMENT_SPEED: f32 = 45.;
const MOVE_FIELD_SIZE: f32 = 100.;

const ZOOM_SPEED: f32 = 20.;
const MIN_HEIGHT: f32 = 30.;
const MAX_HEIGHT: f32 = 150.;

const ROTATE_SPEED: f32 = 0.005;
const ROTATE_SMOOTHNESS: f32 = 20.0;
const MIN_ANGLE: f32 = -1.;
const MAX_ANGLE: f32 = -0.1;

pub struct CameraMovementPlugin;

impl Plugin for CameraMovementPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (walk, rotate, init_look_target))
            .add_observer(zoom);
    }
}

fn walk(
    mut transform: Single<&mut Transform, With<Camera3d>>,
    input: Res<ButtonInput<KeyCode>>,
    window: Single<&Window>,
    time: Res<Time>,
) {
    let forward_dir = (transform.rotation * Vec3::Z).with_y(0.).normalize();
    let side_dir = (transform.rotation * Vec3::X).normalize();

    let mouse_pos = window.cursor_position();

    let side = {
        let pointer_left = mouse_pos.is_some_and(|pos| pos.x < MOVE_FIELD_SIZE);
        let pointer_right = mouse_pos.is_some_and(|pos| window.width() - pos.x < MOVE_FIELD_SIZE);

        if input.pressed(KeyCode::KeyA) || pointer_left {
            -1.
        } else if input.pressed(KeyCode::KeyD) || pointer_right {
            1.
        } else {
            0.
        }
    };

    let height_factor = 1. + transform.translation.y / 85.;

    let forward = {
        let pointer_up = mouse_pos.is_some_and(|pos| pos.y < MOVE_FIELD_SIZE);
        let pointer_down = mouse_pos.is_some_and(|pos| window.height() - pos.y < MOVE_FIELD_SIZE);

        if input.pressed(KeyCode::KeyS) || pointer_down {
            1.
        } else if input.pressed(KeyCode::KeyW) || pointer_up {
            -1.
        } else {
            0.
        }
    };

    transform.translation += (forward_dir * forward + side_dir * side)
        * MOVEMENT_SPEED
        * height_factor
        * time.delta_secs();
}

fn zoom(event: On<Pointer<Scroll>>, mut transform: Single<&mut Transform, With<Camera3d>>) {
    let forward = (transform.rotation * Vec3::Z).normalize();

    let factor = ZOOM_SPEED * -event.y;
    let factor = (forward.y * factor).clamp(
        MIN_HEIGHT - transform.translation.y,
        MAX_HEIGHT - transform.translation.y,
    ) / forward.y;

    transform.translation += forward * factor;
}

#[derive(Component, Default, Clone)]
pub struct LookTarget(Quat);

fn init_look_target(
    cam: Option<Single<(Entity, &Transform), (With<Camera3d>, Without<LookTarget>)>>,
    mut commands: Commands,
) {
    let Some(cam) = cam else { return };
    let (id, &transform) = cam.into_inner();

    commands.entity(id).insert(LookTarget(transform.rotation));
}

fn rotate(
    query: Single<(&mut Transform, &mut LookTarget)>,
    mouse_motion: Res<AccumulatedMouseMotion>,
    mouse_but: Res<ButtonInput<MouseButton>>,
    time: Res<Time>,
) {
    if mouse_but.pressed(MouseButton::Middle) {
        let (mut transform, mut target) = query.into_inner();

        let (x, _, _) = target.0.to_euler(EulerRot::XYZ);

        let angle = -mouse_motion.delta.y * ROTATE_SPEED;
        let angle = angle.clamp(MIN_ANGLE - x, MAX_ANGLE - x);

        target.0 = Quat::from_rotation_y(-mouse_motion.delta.x * ROTATE_SPEED) * target.0;
        target.0 *= Quat::from_rotation_x(angle);

        let t = 1.0 - (-ROTATE_SMOOTHNESS * time.delta_secs()).exp();
        transform.rotation = transform.rotation.slerp(target.0, t);
    }
}
