//! The outline of a part, drawn flat.

use glam::Vec2;

/// A shape with straight sides and round corners.
#[derive(Clone, Debug)]
pub struct Outline {
    corners: Vec<Vec2>,
    round: f32,
}

impl Outline {
    /// Through these corners, in order. `round` is the radius they're rounded with.
    pub fn new(corners: &[Vec2], round: f32) -> Self {
        assert!(corners.len() > 2, "an outline needs three corners");
        Self {
            corners: inset(corners, round),
            round,
        }
    }

    /// Metres from the edge: less than 0 inside, more outside.
    pub fn distance(&self, p: Vec2) -> f32 {
        let count = self.corners.len();
        let (mut nearest, mut inside) = (f32::INFINITY, false);
        for i in 0..count {
            let (a, b) = (self.corners[i], self.corners[(i + 1) % count]);
            let (side, to) = (b - a, p - a);
            let share = (to.dot(side) / side.length_squared()).clamp(0.0, 1.0);
            nearest = nearest.min(to.distance_squared(side * share));
            if (a.y > p.y) != (b.y > p.y) && p.x < a.x + side.x * (p.y - a.y) / side.y {
                inside = !inside;
            }
        }
        let far = nearest.sqrt();
        (if inside { -far } else { far }) - self.round
    }
}

/// All sides moved in by `by`.
fn inset(corners: &[Vec2], by: f32) -> Vec<Vec2> {
    let count = corners.len();
    let area: f32 = (0..count)
        .map(|i| corners[i].perp_dot(corners[(i + 1) % count]))
        .sum();
    let turn = area.signum();
    (0..count)
        .map(|i| {
            let (before, at) = (corners[(i + count - 1) % count], corners[i]);
            let after = corners[(i + 1) % count];
            let (a, b) = ((at - before).normalize(), (after - at).normalize());
            let (na, nb) = (a.perp() * turn, b.perp() * turn);
            // Where the two moved sides meet.
            at + (na + nb) * by / (1.0 + na.dot(nb))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_distance_is_in_metres_and_corners_are_round() {
        let square = [
            Vec2::ZERO,
            Vec2::new(2.0, 0.0),
            Vec2::new(2.0, 1.0),
            Vec2::new(0.0, 1.0),
        ];
        let back: Vec<Vec2> = square.iter().rev().copied().collect();
        for corners in [&square[..], &back] {
            let outline = Outline::new(corners, 0.1);
            assert!((outline.distance(Vec2::new(1.0, 0.5)) + 0.5).abs() < 1e-5);
            assert!((outline.distance(Vec2::new(1.0, 1.2)) - 0.2).abs() < 1e-5);
            assert!(outline.distance(Vec2::new(0.0, 0.5)).abs() < 1e-5);
            // The very corner is cut off.
            let corner = outline.distance(Vec2::ZERO);
            assert!(
                (corner - 0.1 * (2f32.sqrt() - 1.0)).abs() < 1e-5,
                "{corner}"
            );
        }
    }
}
