mod update_graph;

use {
    crate::plugins::ground_movement::update_graph::update_graph,
    bevy::{
        ecs::{lifecycle::HookContext, world::DeferredWorld},
        prelude::*,
    },
    petgraph::graph::UnGraph,
};

pub struct GroundMovementPlugin;

impl Plugin for GroundMovementPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(update_graph).init_resource::<Graph>();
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
pub struct Graph(pub UnGraph<Triangle, ()>);

#[derive(Event)]
pub struct UpdateGraph;

pub struct Triangle(pub [Vec2; 3]);

impl Triangle {
    pub fn center(self) -> Vec2 {
        self.0.iter().sum::<Vec2>() / 3.
    }
}
