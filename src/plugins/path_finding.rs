mod build_path;
mod find_path;
mod update_graph;

use {
    self::{build_path::build_path, find_path::find_path, update_graph::update_graph},
    bevy::{
        ecs::{lifecycle::HookContext, world::DeferredWorld},
        prelude::*,
    },
    petgraph::graph::{NodeIndex, UnGraph},
};

pub struct PathFindingPlugin;

impl Plugin for PathFindingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Graph>()
            .add_observer(update_graph)
            .add_observer(find_path)
            .add_observer(build_path);
    }
}

#[derive(Event)]
pub struct UpdateGraph;

#[derive(Component)]
#[component(immutable)]
#[component(on_insert = trigger_update_graph)]
pub struct Obstacle(pub Vec<[f32; 2]>);

fn trigger_update_graph(mut world: DeferredWorld, _: HookContext) {
    world.trigger(UpdateGraph);
}

#[derive(Resource, Default, Deref, DerefMut)]
struct Graph(pub UnGraph<Triangle, GraphEdge>);

#[derive(Clone, Copy)]
struct Triangle(pub [Vec2; 3]);

impl Triangle {
    pub fn center(self) -> Vec2 {
        self.0.iter().sum::<Vec2>() / 3.
    }

    pub fn contains(self, point: Vec2) -> bool {
        self.sides().iter().all(|&Side([start, end])| {
            let a = end - start;
            let b = point - start;

            let cross = a.x * b.y - a.y * b.x;

            cross >= 0.
        })
    }

    pub fn sides(self) -> [Side; 3] {
        [
            [self.0[0], self.0[1]],
            [self.0[1], self.0[2]],
            [self.0[2], self.0[0]],
        ]
        .map(Side)
    }

    pub fn side_idx(self, side: Side) -> usize {
        self.sides()
            .iter()
            .position(|&other_side| other_side == side)
            .unwrap()
    }
}

#[derive(Clone, Copy)]
struct Side(pub [Vec2; 2]);

impl PartialEq for Side {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0 || self.0 == [other.0[1], other.0[0]]
    }
}

#[derive(Clone, Copy)]
struct GraphEdge {
    pub dist: f32,
    pub side: [Vec2; 2],
}

impl GraphEdge {
    pub fn width(self) -> f32 {
        self.side[0].distance(self.side[1])
    }
}

#[derive(EntityEvent)]
pub struct MovingOrder {
    #[event_target]
    pub id: Entity,
    pub from: Vec2,
    pub to: Vec2,
}

#[derive(EntityEvent)]
pub struct BuildPath {
    #[event_target]
    pub id: Entity,
    pub from: Vec2,
    pub to: Vec2,
    /// triangles in order from start point and to end point
    pub channel: Vec<NodeIndex>,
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
