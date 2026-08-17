use {
    crate::plugins::Obstacle,
    bevy::{ecs::system::SystemParam, prelude::*},
};

#[derive(SystemParam)]
pub struct LineOfSight<'w, 's> {
    obstacles: Query<'w, 's, &'static Obstacle>,
}

impl LineOfSight<'_, '_> {
    pub fn segment_los(&self, segment: [Vec2; 2]) -> bool {
        (self.obstacles.into_iter())
            .flat_map(|obstacle| obstacle.sides())
            .all(|side| !Self::segments_intersection([side, segment]))
    }

    pub fn segments_intersection(segments: [[Vec2; 2]; 2]) -> bool {
        Self::on_different_sides(segments[0], segments[1])
            && Self::on_different_sides(segments[1], segments[0])
    }

    pub fn on_different_sides(segment: [Vec2; 2], other: [Vec2; 2]) -> bool {
        let orientations = other.map(|point| Self::orientation(segment, point));

        orientations.contains(&-1.) && orientations.contains(&1.)
    }

    pub fn orientation(segment: [Vec2; 2], point: Vec2) -> f32 {
        Self::cross(segment[0], segment[1], point).signum()
    }

    pub fn cross(a: Vec2, b: Vec2, c: Vec2) -> f32 {
        (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
    }
}
