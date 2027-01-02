//! How far the fine strip of ground that's drawn along the lap goes to each side. Coarser land dips
//! under it, so both have to know.

use super::{Bank, Lap};
use glam::Vec3;

/// Metres past the asphalt's edge where the strip has its points.
pub const BESIDE: [f32; 15] = [
    0.02, 1.3, 1.6, 5.5, 8.0, 11.0, 14.0, 18.0, 22.0, 26.0, 30.0, 34.0, 39.0, 44.0, 50.0,
];
/// As far as it goes where there's no bank to be drawn.
const LEVEL: f32 = 26.0;
/// Metres along from one that's kept to the next.
const KEPT: f32 = 2.5;

impl Lap {
    /// Metres from the middle to this side: not to where another part of the lap is nearer, as in the
    /// middle of a tight bend.
    pub fn reach(&self, s: f32, side: f32) -> f32 {
        let frame = self.at(s);
        let most = if Bank::at(s.rem_euclid(self.length()), side).is_some() {
            f32::MAX
        } else {
            LEVEL
        };
        let right = Vec3::new(frame.right.x, 0.0, frame.right.z).normalize();
        let own = |out: &f32| {
            let p = frame.pos + right * (frame.half_width + out) * side;
            (self.nearest(p.x, p.z).1 * side - frame.half_width - out).abs() < 0.3
        };
        let out = BESIDE
            .iter()
            .take_while(|out| **out <= most && own(out))
            .last();
        frame.half_width + out.unwrap_or(&BESIDE[0])
    }

    /// The same, looked up: for whoever asks for thousands of places. Never further than it is.
    pub fn reach_near(&self, s: f32, side: f32) -> f32 {
        let many = (self.length() / KEPT).ceil() as usize;
        let all = self.strip.get_or_init(|| {
            let at = |i: usize| i as f32 * self.length() / many as f32;
            let both = |i| [self.reach(at(i), -1.0), self.reach(at(i), 1.0)];
            (0..many).map(both).collect()
        });
        let i = (s.rem_euclid(self.length()) / self.length() * many as f32) as usize % many;
        let k = usize::from(side > 0.0);
        all[i][k].min(all[(i + 1) % many][k])
    }
}
