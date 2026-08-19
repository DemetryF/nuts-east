use {bevy::prelude::*, itertools::Itertools, std::iter};

#[derive(Default, Clone)]
pub struct Polygon(pub Vec<Vec2>);

impl Polygon {
    pub fn area(&self) -> f32 {
        let mut area = 0.;

        for [curr, next] in self.sides() {
            area += curr.x * next.y - next.x * curr.y;
        }

        area.abs()
    }

    pub fn sample_points(&self, count: usize) -> impl Iterator<Item = Vec2> {
        let (min, max) = self.bounding_box();
        let mut points = 0;

        iter::from_fn(move || {
            if points == count {
                return None;
            }

            loop {
                let random_point = Vec2::new(
                    rand::random_range(min.x..max.x),
                    rand::random_range(min.y..max.y),
                );

                if self.contains_strict(random_point) {
                    points += 1;

                    return Some(random_point);
                }
            }
        })
    }

    pub fn bounding_box(&self) -> (Vec2, Vec2) {
        let (min_x, min_y, max_x, max_y) = self.0.iter().copied().fold(
            (0f32, 0f32, 0f32, 0f32),
            |(min_x, min_y, max_x, max_y), p| {
                (
                    min_x.min(p.x),
                    min_y.min(p.y),
                    max_x.max(p.x),
                    max_y.max(p.y),
                )
            },
        );

        (Vec2::new(min_x, min_y), Vec2::new(max_x, max_y))
    }

    pub fn contains_strict(&self, point: Vec2) -> bool {
        self.contains_internal(point, true)
    }

    pub fn contains(&self, point: Vec2) -> bool {
        self.contains_internal(point, false)
    }

    #[inline(always)]
    fn contains_internal(&self, point: Vec2, strict: bool) -> bool {
        let intersections = self
            .sides()
            .map(|side| {
                let ys = side.map(|v| v.y);

                if ys.iter().all(|&y| y < point.y) || ys.iter().all(|&y| y > point.y) {
                    return 0;
                }

                if ys[0] == ys[1] {
                    return 0;
                }

                let dir = (side[1] - side[0]).normalize();
                let tan = dir.x / dir.y;

                let x = side[0].x + tan * (point.y - side[0].y);

                if x < point.x && strict || x <= point.x {
                    1
                } else {
                    0
                }
            })
            .sum::<usize>();

        intersections % 2 == 1
    }

    pub fn sides(&self) -> impl Iterator<Item = [Vec2; 2]> {
        self.0.iter().copied().circular_array_windows()
    }
}
