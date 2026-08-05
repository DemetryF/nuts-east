mod find_path;
mod update_graph;

use {
    self::{find_path::find_path, update_graph::update_graph},
    bevy::{
        ecs::{lifecycle::HookContext, world::DeferredWorld},
        prelude::*,
    },
    petgraph::{graph::UnGraph, matrix_graph::NodeIndex},
};

pub struct GroundMovementPlugin;

impl Plugin for GroundMovementPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Graph>()
            .add_observer(update_graph)
            .add_observer(find_path);
    }
}

#[derive(Component)]
#[component(immutable)]
#[component(on_insert = trigger_update_graph)]
pub struct Obstacle(pub Vec<[f32; 2]>);

fn trigger_update_graph(mut world: DeferredWorld, _: HookContext) {
    world.trigger(UpdateGraph);
}

#[derive(Resource, Default, Deref, DerefMut)]
pub struct Graph(pub UnGraph<Triangle, f32>);

#[derive(Clone, Copy)]
pub struct Triangle(pub [Vec2; 3]);

impl Triangle {
    pub fn center(self) -> Vec2 {
        self.0.iter().sum::<Vec2>() / 3.
    }

    pub fn contains(self, point: Vec2) -> bool {
        self.sides().iter().all(|&[start, end]| {
            let a = end - start;
            let b = point - start;

            let cross = a.x * b.y - a.y * b.x;

            cross <= 0.
        })
    }

    pub fn sides(self) -> [[Vec2; 2]; 3] {
        [
            [self.0[0], self.0[1]],
            [self.0[1], self.0[2]],
            [self.0[2], self.0[0]],
        ]
    }
}

#[derive(Event)]
pub struct UpdateGraph;

#[derive(EntityEvent)]
pub struct FindPath {
    #[event_target]
    pub id: Entity,
    pub from: Vec2,
    pub to: Vec2,
}

#[derive(Component)]
struct Path(Vec<NodeIndex<u32>>);
