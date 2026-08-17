mod find_path;
mod update_graph;

use {
    self::{
        find_path::find_path,
        update_graph::{Graph, Triangles},
    },
    crate::plugins::path_finding::update_graph::{build_graph, trigger_update_graph},
    bevy::prelude::*,
};

pub struct PathFindingPlugin;

impl Plugin for PathFindingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Graph>()
            .add_observer(build_graph)
            .add_observer(trigger_update_graph)
            .add_observer(find_path);
    }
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
