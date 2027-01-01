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

    /// A tree bends the front; the rear wheels are behind a cabin that holds.
    #[test]
    fn a_tree_leaves_a_front_wheel_crooked() {
        let road = TheRoad::default();
        let (mut drive, mut others) =
            Drive::before_crash(Kind::Tree, 100.0, &road).expect("a tree");
        for _ in 0..(6.0 / STEP) as usize {
            drive.decide(&others, &road);
            drive.step(&mut others, &road);
        }
        let bent = drive.car.bent;
        println!("lean {:?}, toe {:?}", bent.lean, bent.toe);
        let [a, b, c, d] = bent.lean.map(f32::abs);
        assert!(a.max(b) > 0.03, "{:?}", bent.lean);
        assert!(c.max(d) < 0.03, "{:?}", bent.lean);
        let upright = |i: usize| {
            let axle = stands(&drive.car, i).rotation * Vec3::X;
            axle.y.abs() < 0.03
        };
        assert!(!upright(0) || !upright(1));
    }
}
