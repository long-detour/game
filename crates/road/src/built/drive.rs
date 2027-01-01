//! Gravel drives that leave the road, for a barn or a house.

use super::Built;
use crate::noise::smoothstep;
use glam::Vec2;

/// Half as wide as the gravel.
const HALF: f32 = 1.35;

/// A drive as a line seen from above, in its mile's own coordinates.
#[derive(Clone, Copy, Debug)]
pub struct Drive {
    pub points: [Vec2; Drive::POINTS],
    low: Vec2,
    high: Vec2,
}

impl Drive {
    /// So few that the ground's shader can have them all.
    pub const POINTS: usize = 12;

    /// A smooth line through these places.
    fn new(through: &[Vec2]) -> Self {
        let last = through.len() - 1;
        let points = std::array::from_fn(|i| {
            let t = i as f32 / (Self::POINTS - 1) as f32 * last as f32;
            let k = (t as usize).min(last - 1);
            let t = t - k as f32;
            let (a, b) = (through[k], through[k + 1]);
            let before = if k > 0 { through[k - 1] } else { a * 2.0 - b };
            let after = if k + 2 <= last {
                through[k + 2]
            } else {
                b * 2.0 - a
            };
            let (from, to) = ((b - before) * 0.5, (after - a) * 0.5);
            let (t2, t3) = (t * t, t * t * t);
            a * (2.0 * t3 - 3.0 * t2 + 1.0)
                + from * (t3 - 2.0 * t2 + t)
                + b * (3.0 * t2 - 2.0 * t3)
                + to * (t3 - t2)
        });
        let room = Vec2::splat(4.0);
        Self {
            points,
            low: points.iter().copied().reduce(Vec2::min).unwrap() - room,
            high: points.iter().copied().reduce(Vec2::max).unwrap() + room,
        }
    }

    /// How far its middle is from a place, if that's near.
    fn distance(&self, at: Vec2) -> Option<f32> {
        if at.cmplt(self.low).any() || at.cmpgt(self.high).any() {
            return None;
        }
        let to = |ends: &[Vec2]| {
            let along = ends[1] - ends[0];
            let t = (at - ends[0]).dot(along) / along.length_squared();
            at.distance(ends[0] + along * t.clamp(0.0, 1.0))
        };
        self.points.windows(2).map(to).reduce(f32::min)
    }
}

impl Built {
    pub(super) fn find_drives(&self) -> Vec<Drive> {
        let place = |&(s, lateral): &(f32, f32)| {
            let frame = self.at(s);
            let right = Vec2::new(frame.right.x, frame.right.z).normalize();
            Vec2::new(frame.pos.x, frame.pos.z) + right * lateral
        };
        let drive = |through: &Vec<(f32, f32)>| {
            let through: Vec<_> = through.iter().map(place).collect();
            Drive::new(&through)
        };
        self.mile.drives.iter().map(drive).collect()
    }

    pub fn drives(&self) -> &[Drive] {
        &self.drives
    }

    fn to_drive(&self, x: f32, z: f32) -> f32 {
        let near = self.drives.iter();
        let near = near.filter_map(|drive| drive.distance(Vec2::new(x, z)));
        near.fold(f32::MAX, f32::min)
    }

    /// Whether a place is within `room` of a drive's gravel.
    pub(super) fn on_drive(&self, x: f32, z: f32, room: f32) -> bool {
        self.to_drive(x, z) < HALF + room
    }

    /// How far the ditch is filled in, 0 to 1, for a drive to cross it.
    pub(super) fn filled(&self, x: f32, z: f32) -> f32 {
        1.0 - smoothstep(HALF + 0.3, HALF + 1.5, self.to_drive(x, z))
    }
}
