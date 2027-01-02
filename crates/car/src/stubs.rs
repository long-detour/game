//! What's left where a wheel came off: a hub that scrapes along. It holds the car up, but lower, and
//! it has no grip to speak of, so the car leans there and pulls to that side by itself.

use crate::{Car, Hit, WHEEL_RADIUS};
use glam::Vec3;

/// How much lower the car is there: a tyre's radius less that of the brake disc.
pub const LOWER: f32 = WHEEL_RADIUS - 0.17;
/// Steel on asphalt.
const SCRAPES: f32 = 0.45;
/// It holds fully against what's faster than this, m/s.
const CREEPS: f32 = 0.6;

impl Car {
    /// How many wheels it still has, as a share of four.
    pub(crate) fn whole(&self) -> f32 {
        self.bent.lost.iter().filter(|lost| !**lost).count() as f32 / 4.0
    }

    /// How fast the driven wheels turn. The one that's left has the engine for itself.
    pub(crate) fn driven(&self) -> f32 {
        let [.., left, right] = self.wheels.map(|wheel| wheel.spin);
        match self.bent.lost {
            [_, _, true, true] => 0.0,
            [_, _, true, _] => right,
            [_, _, _, true] => left,
            _ => (left + right) * 0.5,
        }
    }

    /// The force of the ground on the stub of wheel `i`, which is at `contact` from the centre of mass.
    pub(crate) fn scrape(&mut self, i: usize, contact: Vec3, hit: &Hit) -> Vec3 {
        let n = hit.normal;
        let v = self.vel + self.ang.cross(contact);
        let along = v - n * v.dot(n);
        let wheel = &mut self.wheels[i];
        wheel.spin = 0.0;
        // It digs itself into soft ground.
        let holds = (SCRAPES + hit.drag) * wheel.load;
        n * wheel.load - along / along.length().max(CREEPS) * holds
    }
}
