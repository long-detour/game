//! What a lake does to a car: it brakes it, carries it for a while, and fills it up. The engine bay
//! fills first, so the car goes down by its nose.

use crate::{BODY_FLOOR, CG_HEIGHT, Car, HALF_LENGTH, HALF_WIDTH};
use glam::Vec3;

/// All zero on land.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Water {
    /// How high it stands in the world, where the car is in it.
    pub level: f32,
    /// How much of the body is under it, 0 to 1.
    pub under: f32,
    /// How much of the air in each quarter of the car's length is gone, 0 to 1, from the front.
    pub full: [f32; 4],
}

impl Water {
    /// It has reached the engine's air: that's off for good.
    pub fn drowned(&self) -> bool {
        self.full[0] > 0.5
    }
}

/// Seconds until each quarter has filled, if it's all under water: the engine bay is open from
/// below, the doors leak, and the boot is the last.
const FILLS: [f32; 4] = [1.8, 3.2, 3.8, 6.0];
/// How high each quarter is above the floor, metres.
const HIGH: [f32; 4] = [0.62, 1.05, 1.05, 0.68];
/// The part of its outline that keeps water out, while there's air in it.
const TIGHT: f32 = 0.6;
/// Newtons that steel, seats and tyres weigh less under water, together.
const SOLID: f32 = 0.28 * WEIGHT;
/// Of a cubic metre of water, newtons.
const WEIGHT: f32 = 9810.0;
/// Newtons at 1 m/s with all of it under: sideways, up or down, and forward.
const DRAG: Vec3 = Vec3::new(2600.0, 3600.0, 420.0);

impl Car {
    /// One short step in still water that stands at this height.
    pub(crate) fn float(&mut self, level: Option<f32>, dt: f32) {
        let Some(level) = level.filter(|level| self.pos.y - 2.8 < *level) else {
            self.water.under = 0.0;
            return;
        };
        let (mut force, mut torque, mut under) = (Vec3::ZERO, Vec3::ZERO, 0.0);
        let floor = 0.25 * HALF_LENGTH * HALF_WIDTH;
        // Two columns side by side in each quarter.
        for i in 0..8 {
            let (row, high) = (i / 2, HIGH[i / 2]);
            let x = if i % 2 == 0 { -0.55 } else { 0.55 };
            let z = (row as f32 - 1.5) * 0.5 * HALF_LENGTH;
            let bottom = Vec3::new(x * HALF_WIDTH, BODY_FLOOR - CG_HEIGHT, z);
            let (low, top) = (
                self.pos + self.rot * bottom,
                self.pos + self.rot * (bottom + Vec3::Y * high),
            );
            let share = wet(low.y, top.y, level);
            if share == 0.0 {
                continue;
            }
            under += share / 8.0;
            let air = 1.0 - self.water.full[row];
            let lift = (floor * 2.0 * high * TIGHT * air * WEIGHT + SOLID / 8.0) * share;
            self.water.full[row] = (1.0 - air + share * 0.5 * dt / FILLS[row]).min(1.0);
            // It works in the middle of what's under water.
            let lowest = if low.y < top.y { low } else { top };
            let highest = if low.y < top.y { top } else { low };
            let arm = lowest.lerp(highest, share * 0.5) - self.pos;
            let v = self.rot.inverse() * (self.vel + self.ang.cross(arm));
            // Never more than stops it.
            let most = 0.2 * self.make.mass / 8.0 / dt;
            let slows = (DRAG * (v.length() + 0.4) * share / 8.0).min(Vec3::splat(most));
            let push = Vec3::Y * lift - self.rot * (v * slows);
            force += push;
            torque += arm.cross(push);
        }
        self.water.level = level;
        self.water.under = under;
        self.moved_by(force, torque, dt);
    }
}

/// How much of a column from `low` to `top` is under `level`, whichever end is up.
fn wet(low: f32, top: f32, level: f32) -> f32 {
    let (low, top) = (low.min(top), low.max(top));
    ((level - low) / (top - low).max(0.05)).clamp(0.0, 1.0)
}
