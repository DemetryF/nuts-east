mod find_path;
mod update_graph;

use {
    self::{
        find_path::find_path,
        update_graph::{Graph, Triangles, UpdateGraph},
    },
    crate::plugins::path_finding::update_graph::build_graph,
    bevy::{
        ecs::{lifecycle::HookContext, world::DeferredWorld},
        prelude::*,
    },
    std::iter::{self, chain},
};

pub struct PathFindingPlugin;

impl Plugin for PathFindingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Graph>()
            .add_observer(build_graph)
            .add_observer(find_path);
    }
}

/// Terrain obstacle
/// The points must be provided in CW order
#[derive(Component, Deref, DerefMut)]
#[component(immutable)]
#[component(on_insert = trigger_update_graph)]
pub struct Obstacle(pub Vec<Vec2>);

impl Obstacle {
    pub fn sides(&self) -> impl Iterator<Item = [Vec2; 2]> {
        let sides = self.0.array_windows().copied();

        let last_side = [
            self.last().copied().unwrap(),
            self.first().copied().unwrap(),
        ];

        chain(sides, iter::once(last_side))
    }
}

fn trigger_update_graph(mut world: DeferredWorld, _: HookContext) {
    world.trigger(UpdateGraph);
}

/// Path in order from endpoint to startpoint
#[derive(Component, Deref, DerefMut)]
pub struct Path(pub Vec<Waypoint>);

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
