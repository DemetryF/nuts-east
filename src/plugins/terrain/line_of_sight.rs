use {
    crate::plugins::{Forest, Obstacle},
    bevy::{ecs::system::SystemParam, prelude::*},
    std::iter::chain,
};

#[derive(SystemParam)]
pub struct LineOfSight<'w, 's> {
    obstacles: Query<'w, 's, &'static Obstacle>,
    forests: Query<'w, 's, &'static Forest>,
}

impl LineOfSight<'_, '_> {
    pub fn segment_terrain(&self, segment: [Vec2; 2]) -> TerrainKind {
        if (self.forests.iter()).any(|f| segment.iter().all(|&p| f.0.contains(p))) {
            TerrainKind::Forest
        } else {
            TerrainKind::Rough
        }
    }

    pub fn terrain_at(&self, pos: Vec2) -> TerrainKind {
        if self.forests.iter().any(|f| f.0.contains(pos)) {
            TerrainKind::Forest
        } else {
            TerrainKind::Rough
        }
    }

    /// returns true, if segment doesn't intersect any obstacle and lies within uniform terrain
    /// e.g it's fully inside a forest
    pub fn terrain_segment(&self, segment: [Vec2; 2]) -> bool {
        let polys = chain(
            self.obstacles.iter().map(|o| &o.0),
            self.forests.iter().map(|f| &f.0),
        );

        polys
            .flat_map(|p| p.sides())
            .all(|side| !Self::segments_intersect([side, segment]))
    }

    pub fn segment(&self, segment: [Vec2; 2]) -> bool {
        (self.obstacles.into_iter())
            .flat_map(|obstacle| obstacle.sides())
            .all(|side| !Self::segments_intersect([side, segment]))
    }

    pub fn segments_intersect(segments: [[Vec2; 2]; 2]) -> bool {
        Self::on_different_sides(segments[0], segments[1])
            && Self::on_different_sides(segments[1], segments[0])
    }

    pub fn on_different_sides(segment: [Vec2; 2], points: [Vec2; 2]) -> bool {
        let [a, b] = points.map(|point| Self::orientation(segment, point));

        a * b < 0
    }

    pub fn orientation(segment: [Vec2; 2], point: Vec2) -> i8 {
        let cross = Self::cross(segment[0], segment[1], point);

        match cross {
            _ if cross > f32::EPSILON => 1,
            _ if cross < -f32::EPSILON => -1,
            _ => 0,
        }
    }

    pub fn cross(a: Vec2, b: Vec2, c: Vec2) -> f32 {
        (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TerrainKind {
    Rough,
    Forest,
}
