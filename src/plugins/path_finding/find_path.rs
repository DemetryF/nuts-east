use super::{Graph, Triangles};
use bevy::prelude::*;

#[derive(EntityEvent)]
pub struct FindPath {
    #[event_target]
    pub entity: Entity,
    pub from: Vec2,
    pub to: Vec2,
}

pub fn find_path(event: On<FindPath>, graph: Res<Graph>, triangles: Res<Triangles>) {}
