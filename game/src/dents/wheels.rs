//! Wheels that stand crooked after a crash: `crates/car/src/bent.rs` says how much, and drives
//! like it.

use bevy::prelude::*;
use car::Car;

/// How much further a wheel is seen to turn than it steers: a car whose wheel really pointed there
/// could hardly be driven on.
const SHOWS: f32 = 3.0;
/// How much of its lean the rim itself has: it wobbles by that as it rolls.
const WOBBLES: f32 = 0.25;

/// Where wheel `i` is on its car, and how it stands.
pub fn stands(car: &Car, i: usize) -> Transform {
    let (wheel, lean) = (&car.wheels[i], car.bent.lean[i]);
    Transform {
        translation: wheel.centre,
        rotation: Quat::from_rotation_y(-wheel.steer - car.bent.toe[i] * SHOWS)
            * Quat::from_rotation_z(lean)
            * Quat::from_rotation_x(-wheel.angle)
            * Quat::from_rotation_z(lean * WOBBLES),
        ..default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{drive::Drive, world::TheRoad};
    use car::STEP;
    use robot::crash::Kind;

    /// What's left of the car a moment after a crash at `faster` times the usual speed.
    fn after(kind: Kind, faster: f32) -> Car {
        let road = TheRoad::default();
        let (mut drive, mut others) = Drive::before_crash(kind, 300.0, &road).expect("a place");
        drive.car.vel *= faster;
        for _ in 0..(6.0 / STEP) as usize {
            drive.decide(&others, &road);
            drive.step(&mut others, &road);
        }
        let bent = drive.car.bent;
        println!(
            "{kind:?} x{faster}: lean {:?}, toe {:?}",
            bent.lean, bent.toe
        );
        drive.car
    }

    #[test]
    fn a_hard_crash_leaves_a_front_wheel_crooked() {
        for kind in [Kind::Tree, Kind::Car, Kind::Rail] {
            for faster in [1.0, 1.5, 2.0] {
                after(kind, faster);
            }
        }
        let car = after(Kind::Car, 1.5);
        let upright = |i: usize| (stands(&car, i).rotation * Vec3::X).y.abs() < 0.03;
        assert!(!upright(0) || !upright(1), "{:?}", car.bent.lean);
    }

    #[test]
    fn a_whole_car_has_upright_wheels() {
        let car = after(Kind::Bush, 1.0);
        for i in 0..4 {
            assert!((stands(&car, i).rotation * Vec3::X).y.abs() < 1e-3);
        }
    }
}
