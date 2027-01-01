//! Gravel drives that leave the road, for a barn or a house.

use super::Built;
use crate::noise::smoothstep;
use glam::Vec2;

/// Half as wide as the gravel.
const HALF: f32 = 1.35;

/// A drive as a line seen from above, in its mile's own coordinates.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Drive {
    points: [Vec2; Drive::POINTS],
    low: Vec2,
    high: Vec2,
}

impl Drive {
    const POINTS: usize = 12;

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

    fn is_near(&self, at: Vec2) -> bool {
        at.cmpge(self.low).all() && at.cmple(self.high).all()
    }

    /// How far its middle is from a place, if that's near.
    fn distance(&self, at: Vec2) -> Option<f32> {
        self.is_near(at).then(|| self.beside(at).0.abs())
    }

    /// Metres to the right of its middle, and past its nearer end.
    fn beside(&self, at: Vec2) -> (f32, f32) {
        let mut best = (f32::MAX, 0.0);
        for (i, ends) in self.points.windows(2).enumerate() {
            let way = ends[1] - ends[0];
            let long = way.length();
            let t = (at - ends[0]).dot(way) / (long * long);
            let off = at - ends[0] - way * t.clamp(0.0, 1.0);
            if off.length() < best.0.abs() {
                let before = if i == 0 { -t } else { 0.0 };
                let after = if i + 2 == Self::POINTS { t - 1.0 } else { 0.0 };
                let right = if way.perp_dot(off) < 0.0 { -1.0 } else { 1.0 };
                best = (off.length() * right, before.max(after).max(0.0) * long);
            }
        }
        best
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

    /// For each of these places the metres to the right of a drive's middle and past its end, if
    /// one is near any of them. Between places it may be interpolated.
    pub fn beside_drive(&self, places: &[Vec2]) -> Option<Vec<Vec2>> {
        let drives = self.drives.iter();
        let mut drives = drives.filter(|drive| places.iter().any(|&p| drive.is_near(p)));
        let drive = drives.next()?;
        Some(places.iter().map(|&p| drive.beside(p).into()).collect())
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
