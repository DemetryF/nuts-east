mod find_path;
mod update_graph;

use {
    self::update_graph::{Graph, Triangles, UpdateGraph},
    bevy::{
        ecs::{lifecycle::HookContext, world::DeferredWorld},
        prelude::*,
    },
};

pub struct PathFindingPlugin;

impl Plugin for PathFindingPlugin {
    fn build(&self, app: &mut App) {
        // app.init_resource::<Graph>()
        //     .add_observer(update_graph)
        //     .add_observer(find_path)
        //     .add_observer(build_path);
    }
}

/// Terrain obstacle
/// The points must be provided in CW order
#[derive(Component)]
#[component(immutable)]
#[component(on_insert = trigger_update_graph)]
pub struct Obstacle(pub Vec<[f32; 2]>);

fn trigger_update_graph(mut world: DeferredWorld, _: HookContext) {
    world.trigger(UpdateGraph);
}

/// Path in order from endpoint to startpoint
#[derive(Component, Deref, DerefMut)]
pub struct Waypoints(pub Vec<Waypoint>);

#[derive(Clone, Copy)]
pub struct Waypoint {
    pub pos: Vec2,
    pub normal: Option<Vec2>,
}

impl Waypoint {
    pub fn new(pos: Vec2) -> Self {
        Self { pos, normal: None }
    }

    pub fn with_normal(pos: Vec2, normal: Vec2) -> Self {
        Self {
            pos,
            normal: Some(normal),
        }
    }
}
