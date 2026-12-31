//! In at the door, onto the back seat, and out again.

use super::does::{Does, Dog};
use crate::person::seen::Seen;
use bevy::math::{Quat, Vec3};

/// Where it gets in, in the car, and where it sits. Its paws are at a dog's 0.
pub const DOOR: Vec3 = Vec3::new(-1.35, 0.0, 0.85);
const SEAT: Vec3 = Vec3::new(-0.36, 0.265, 0.93);
/// Seconds to jump in or out, and how high, metres.
pub const JUMP: f32 = 0.5;
const HIGH: f32 = 0.55;

impl Dog {
    /// How far it is on the back seat, 0 to 1.
    pub fn seated(&self) -> f32 {
        match self.does {
            Does::GetsIn(t) => (t / JUMP).min(1.0),
            Does::Rides => 1.0,
            Does::GetsOut(t) => 1.0 - (t / JUMP).min(1.0),
            _ => 0.0,
        }
    }

    /// Where it is, and how it's turned.
    pub fn stance(&self, car: &Seen) -> (Vec3, Quat) {
        if let Some(boat) = self.shore.boat.filter(|_| self.afloat() > 0.0) {
            return self.sails(&boat);
        }
        let share = self.seated();
        if share == 0.0 {
            return self.feet.stance();
        }
        // Across the seat, to the window.
        let sits = car.turned * Quat::from_rotation_y(1.05);
        let seat = car.at + car.turned * SEAT;
        let door = car.at + car.turned * DOOR;
        let jumps = Vec3::Y * HIGH * 4.0 * share * (1.0 - share);
        let inwards = car.turned * Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2);
        let turned = if matches!(self.does, Does::GetsOut(_)) {
            sits
        } else {
            inwards.slerp(sits, ((share - 0.5) * 2.0).max(0.0))
        };
        (door.lerp(seat, share) + jumps, turned)
    }
}
