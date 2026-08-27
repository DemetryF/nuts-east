use {
    super::TerrainKind,
    crate::plugins::{LineOfSight, Path},
    bevy::prelude::*,
    std::f32::consts::PI,
};

pub struct GroundMovementPlugin;

impl Plugin for GroundMovementPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                (reach_waypoint, init_waypoint, go_to_waypoint).chain(),
                update_current_max_speed,
            ),
        );
    }
}

#[derive(EntityEvent)]
pub struct MovingOrder {
    #[event_target]
    pub id: Entity,
    pub from: Vec2,
    pub to: Vec2,
}

#[derive(Component)]
struct CurrentWaypoint {
    pub pos: Vec2,
    pub radius: f32,
    pub first: bool,
}

fn init_waypoint(
    units: Query<(Entity, &mut Path, &CurrMaxSpeed, &AngularSpeed), Without<CurrentWaypoint>>,
    mut commands: Commands,
) {
    for (id, mut waypoints, &max_speed, &angular_speed) in units {
        let turn_radius = (max_speed.0 / angular_speed.0).sqrt();

        let prev = waypoints.pop().unwrap();
        let first = prev.normal.is_none();

        let Some(curr) = waypoints.last() else {
            commands.entity(id).remove::<Path>();
            continue;
        };

        let next = waypoints.iter().nth_back(1);

        if let Some(&next) = next {
            let next = next.pos;

            let point = curr.pos + curr.normal.unwrap() * 4.;

            let angle = (prev.pos - point).angle_to(next - point);

            let radius = turn_radius * (PI / 2. - angle / 2.).tan().abs();
            let radius = radius.max(3.);

            commands.entity(id).insert(CurrentWaypoint {
                pos: point,
                radius,
                first,
            });

            let point = curr.pos;

            commands.spawn_scene(bsn! {
                Mesh3d(asset_value(Segment3d {
                    vertices: [point.extend(0.).xzy(), point.extend(20.).xzy()],
                }))
                MeshMaterial3d<StandardMaterial>(asset_value(Color::BLACK))
            });
        } else {
            let pos = curr.pos;
            let radius = 2.;

            commands
                .entity(id)
                .insert(CurrentWaypoint { pos, radius, first });
        }
    }
}

fn reach_waypoint(units: Query<(Entity, &CurrentWaypoint, &Transform)>, mut commands: Commands) {
    for (id, waypoint, transform) in units {
        if waypoint.pos.distance(transform.translation.xz()) <= waypoint.radius {
            commands.entity(id).remove::<CurrentWaypoint>();
        }
    }
}

/// Absolute max speed of unit that can be reached in the best conditions
#[derive(Component, Clone, Copy, Deref)]
pub struct AbsMaxSpeed(pub f32);

/// Current max speed that can be reached in current conditions
#[derive(Component, Clone, Copy)]
pub struct CurrMaxSpeed(pub f32);

fn update_current_max_speed(
    query: Query<(Entity, &AbsMaxSpeed, &Transform)>,
    los: LineOfSight,
    mut commands: Commands,
) {
    for (id, abs, transform) in query {
        let speed = {
            match los.terrain_at(transform.translation.xz()) {
                TerrainKind::Rough => abs.0,
                TerrainKind::Forest => abs.0 * 0.5,
            }
        };

        commands.entity(id).insert(CurrMaxSpeed(speed));
    }
}

/// max turning speed, radians per second
#[derive(Component, Clone, Copy)]
pub struct AngularSpeed(pub f32);

fn go_to_waypoint(
    units: Query<(
        &CurrentWaypoint,
        &mut Transform,
        &CurrMaxSpeed,
        &AngularSpeed,
    )>,
    time: Res<Time>,
) {
    for (waypoint, mut transform, max_speed, max_ang_speed) in units {
        let max_turn_angle = max_ang_speed.0 * time.delta_secs();
        let max_driven_dist = max_speed.0 * time.delta_secs();

        let unit_dir = (transform.rotation * Vec3::Z).xz();
        let target_dir = (waypoint.pos - transform.translation.xz()).normalize();

        let target_angle = target_dir.angle_to(unit_dir);

        let dist = unit_dir.extend(0.).xzy() * max_driven_dist;

        if !waypoint.first || target_angle < PI / 16. {
            transform.translation += dist;
        }

        let angle = target_angle.abs().min(max_turn_angle.abs()) * target_angle.signum();

        transform.rotate_local_y(angle);
    }
}
