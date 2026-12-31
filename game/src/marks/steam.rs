//! Steam from under a bonnet that's folded into the engine: yours, and those near you.

use super::puffs::Puffs;
use crate::{drive::Drive, traffic::Others};
use bevy::prelude::*;
use car::Car;
use wreck::Wreck;

/// Farther away than this nobody sees it, in metres.
const NEAR: f32 = 70.0;
/// Puffs a second at the most, from one car.
const MOST: f32 = 12.0;
/// Where it comes out, in the car's frame.
const GRILLE: Vec3 = Vec3::new(0.0, 0.80, -1.35);

/// The middle of the radiator, and how far it's pushed in before it leaks, in metres: a tree at
/// 35 km/h.
const RADIATOR: Vec3 = Vec3::new(0.0, 0.50, -1.80);
const LEAKS: f32 = 0.2;

/// Puffs a second from a car whose radiator has been pushed in this far.
fn rate(pushed: f32) -> f32 {
    ((pushed - LEAKS) * 45.0).clamp(0.0, MOST)
}

pub fn steam(
    drive: Res<Drive>,
    others: Res<Others>,
    time: Res<Time>,
    mut puffs: ResMut<Puffs>,
    mut due: Local<f32>,
) {
    let dt = time.delta_secs().min(0.1);
    let yours = (&drive.car, &drive.wreck);
    let theirs = others.0.others.iter().map(|other| &other.car);
    for (car, wreck) in std::iter::once(yours).chain(theirs.zip(&others.0.wrecks)) {
        // For a whole car this is all it costs.
        if wreck.version() == 0 || car.pos.distance_squared(drive.car.pos) > NEAR * NEAR {
            continue;
        }
        *due += rate(wreck.moved_at(RADIATOR).length()) * dt;
        if *due >= 1.0 {
            *due -= 1.0;
            puff(&mut puffs, car, wreck);
        }
    }
}

fn puff(puffs: &mut Puffs, car: &Car, wreck: &Wreck) {
    let (origin, turn) = car.model();
    let at = origin + turn * (GRILLE + wreck.moved_at(GRILLE));
    puffs.rise(at, car.vel);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_worse_wreck_steams_more_and_a_whole_car_not_at_all() {
        assert_eq!(rate(0.0), 0.0);
        assert_eq!(rate(0.09), 0.0, "a tree at 20 km/h");
        assert!(rate(0.3) > 0.0 && rate(0.3) < rate(0.41) && rate(1.0) <= MOST);
    }
}
