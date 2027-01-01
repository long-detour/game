//! Who sits at the wheels: yours follows it, see `you.rs`, and in the other cars somebody holds
//! it still. It's them who come over after a crash, see `visit.rs`.

use crate::{
    car_body::{OURS, Seat, Shape, seat},
    person::{self, Clothes, FINGERS, Hat, Pose},
};
use bevy::prelude::*;

pub const DRIVERS: [Clothes; 4] = [
    Clothes {
        skin: 0xc48f70,
        hair: 0x5a4028,
        long: 0.02,
        hat: Hat::None,
        jacket: 0x3d5a45,
        trousers: 0x3a3f4a,
        shoes: 0x2b2420,
        pack: 0x3a3f4a,
    },
    Clothes {
        skin: 0x6b4630,
        hair: 0x17110e,
        long: 0.10,
        hat: Hat::None,
        jacket: 0xa8552f,
        trousers: 0x2c3444,
        shoes: 0x4a3a2c,
        pack: 0x3a3f4a,
    },
    Clothes {
        skin: 0xe2b79c,
        hair: 0xb58a4c,
        long: 0.05,
        hat: Hat::Beanie(0x2f4a6b),
        jacket: 0x8a8f96,
        trousers: 0x4a4038,
        shoes: 0x26282c,
        pack: 0x3a3f4a,
    },
    // In the campers, with a straw hat.
    Clothes {
        skin: 0x9a6a4c,
        hair: 0x2a1c14,
        long: 0.08,
        hat: Hat::Brim(0xc9a45c),
        jacket: 0x7a3b22,
        trousers: 0x4d5a66,
        shoes: 0x3a2c20,
        pack: 0x3a3f4a,
    },
];

/// Which of `DRIVERS` it is, in the car that looks like that.
pub fn who(looks: u32) -> usize {
    if ::traffic::camper(looks) {
        3
    } else {
        // The paint goes by the same number; so that not all in red cars are the same one.
        (looks / 7) as usize % 3
    }
}

/// A place at a wheel.
pub struct Place {
    /// Where the feet of somebody would be who sits there, and stands up.
    pub seat: Vec3,
    /// The steering wheel's rim, 1 long from its middle.
    pub rim: Transform,
    /// How far the knees are bent, radians.
    knees: f32,
}

/// How far round the rim a hand goes with the wheel before it takes hold again, radians.
const REACH: f32 = 1.0;

impl Place {
    /// In a coupe, with the front wheels that far to the right.
    pub fn coupe(steer: f32) -> Self {
        Self::at(&OURS, steer)
    }

    /// In yours, whichever it is.
    pub fn yours(steer: f32) -> Self {
        Self::at(seat(), steer)
    }

    fn at(seat: &Seat, steer: f32) -> Self {
        Self {
            seat: seat.feet,
            rim: seat.rim(steer, REACH),
            knees: seat.knees,
        }
    }

    /// In a camper one sits high, and the wheel lies flatter.
    pub fn camper() -> Self {
        Self {
            seat: Vec3::new(-0.40, -0.17, -1.17),
            rim: Transform::from_xyz(-0.40, 1.21, -1.36)
                .with_rotation(Quat::from_rotation_x(-0.75))
                .with_scale(Vec3::splat(0.185)),
            // The front is close.
            knees: 1.7,
        }
    }

    /// In the car of whoever looks like that.
    pub fn of(looks: u32) -> Self {
        if ::traffic::camper(looks) {
            Self::camper()
        } else {
            Self::coupe(0.0)
        }
    }

    /// The same with the right hand `up` from the wheel, 0 to 1. `sway`, -1 to 1, is to wave.
    pub fn greets(&self, pose: Pose, up: f32, sway: f32) -> Pose {
        if up < 0.001 {
            return pose;
        }
        let mut lifted = pose;
        let hand = self.rim.translation - self.seat + Vec3::new(0.25 + 0.07 * sway, 0.19, -0.08);
        lifted.reach(1, hand, Vec3::NEG_Z);
        lifted.turns[FINGERS[1]] = Quat::from_rotation_z(-0.1);
        pose.towards(&lifted, up)
    }

    /// Sits there with both hands on the rim.
    pub fn sits(&self, lean: Quat) -> Pose {
        let mut pose = Pose::sit();
        pose.turns[person::HIPS] *= lean;
        for i in 0..2 {
            pose.turns[person::SHIN[i]] = Quat::from_rotation_x(-self.knees);
            // At ten to two; far round, they let the rim slide through. The palm outside it, and
            // the knuckles beyond, so that the fingers close behind it.
            let side = [-1.0, 1.0][i];
            let knuckles = Vec3::new(side * 1.02, 0.46, -0.25);
            let palm = self.rim.rotation * Vec3::new(-side, -0.4, 0.0);
            pose.reach(i, self.rim.transform_point(knuckles) - self.seat, palm);
        }
        pose
    }

    /// Somebody who sits there and doesn't move, as a part of the car.
    pub fn taken(&self, by: &Clothes) -> Shape {
        let mut shape = person::posed(by, &self.sits(Quat::IDENTITY));
        for p in &mut shape.positions {
            *p = (Vec3::from(*p) + self.seat).to_array();
        }
        shape
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::car_body::{Which, which};

    #[test]
    fn the_hands_stay_on_the_rim() {
        let steers = [-0.6, -0.2, 0.0, 0.1, 0.35, 0.6].map(Place::coupe);
        for place in steers.into_iter().chain([Place::camper()]) {
            let pose = place.sits(Quat::IDENTITY);
            for i in 0..2 {
                let on = place
                    .rim
                    .compute_affine()
                    .inverse()
                    .transform_point3(pose.hand(i) + place.seat);
                // The palm is round it: a few centimetres from its middle.
                assert!(
                    (on.with_z(0.0).length() - 1.0).abs() < 0.2,
                    "beside the rim: {on}"
                );
            }
        }
    }

    #[test]
    fn whoever_drives_fits_in_the_car() {
        let places = || [Place::coupe(0.0), Place::yours(0.0), Place::camper()];
        // The pickup's cab is higher than the others' roofs.
        let yours = if which() == Which::Howl { 1.19 } else { 1.16 };
        for (place, roof) in places().into_iter().zip([1.29, yours, 1.74]) {
            for clothes in &DRIVERS {
                let shape = place.taken(clothes);
                let top = shape.positions.iter().map(|p| p[1]).fold(0.0, f32::max);
                assert!(top < roof, "through the roof: {top}");
            }
        }
        for place in places() {
            let heel = place.sits(Quat::IDENTITY).heel() + place.seat.y;
            assert!((0.15..0.45).contains(&heel), "not on the floor: {heel}");
        }
    }
}
