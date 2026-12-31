//! A car, as somebody on foot sees it, and the way round it.

use bevy::math::{EulerRot, Quat, Vec3};

/// A car, with a hand's breadth round it: half as wide, its front and its back.
pub const WIDE: f32 = 1.12;
pub const LONG: (f32, f32) = (-2.35, 2.45);

/// A car, as somebody on foot sees it.
#[derive(Clone, Copy)]
pub struct Seen {
    pub at: Vec3,
    pub turned: Quat,
    pub going: Vec3,
}

impl Seen {
    pub fn within(&self, p: Vec3) -> Vec3 {
        self.turned.inverse() * (p - self.at)
    }

    /// Where to walk first on the way between two places: there, or a corner of the car.
    pub fn round(&self, from: Vec3, to: Vec3) -> Vec3 {
        let (a, b) = (self.within(from).with_y(0.0), self.within(to).with_y(0.0));
        if !crosses(a, b) {
            return to;
        }
        let (x, front, rear) = (WIDE + 0.3, LONG.0 - 0.3, LONG.1 + 0.3);
        let corners = [(-x, front), (x, front), (-x, rear), (x, rear)];
        let long = |corner: &Vec3| {
            // One from which it's straight on is worth a detour.
            let then = if crosses(*corner, b) { 4.0 } else { 0.0 };
            a.distance(*corner) + corner.distance(b) + then
        };
        corners
            .map(|(x, z)| Vec3::new(x, 0.0, z))
            .into_iter()
            .filter(|corner| !crosses(a, *corner) && a.distance(*corner) > 0.05)
            .min_by(|p, q| long(p).total_cmp(&long(q)))
            .map_or(to, |corner| self.at + self.turned * corner)
    }
}

/// Whether the straight way between two places goes through a car that stands at 0.
fn crosses(a: Vec3, b: Vec3) -> bool {
    let (mut from, mut to) = (0.0f32, 1.0f32);
    let sides = [
        (a.x, b.x, -WIDE - 0.01, WIDE + 0.01),
        (a.z, b.z, LONG.0 - 0.01, LONG.1 + 0.01),
    ];
    for (a, b, low, high) in sides {
        let by = b - a;
        if by.abs() < 1e-4 {
            if a < low || a > high {
                return false;
            }
            continue;
        }
        let (s, t) = ((low - a) / by, (high - a) / by);
        (from, to) = (from.max(s.min(t)), to.min(s.max(t)));
    }
    from < to
}

/// Radians to the left, and up, to look at a place.
pub fn looks(turned: Quat, eyes: Vec3, at: Vec3) -> (f32, f32) {
    let way = turned.inverse() * (at - eyes);
    let (yaw, pitch, _) =
        Quat::from_rotation_arc(Vec3::NEG_Z, way.normalize_or(Vec3::NEG_Z)).to_euler(EulerRot::YXZ);
    (yaw, pitch)
}
