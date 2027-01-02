//! Lamps that break when the metal round them folds. The shader leaves out what's gone
//! (`look/bent.wesl`); here their glass flies, and `night.rs` asks which of yours still shine.

use super::{Battered, bumpers::AllCars, heard::Ears, shards::Shards};
use crate::sound::Around;
use bevy::prelude::*;
use wreck::Wreck;

/// Metal that has moved this far, in metres, has broken the lamp in it. As in `bent.wesl`.
const BREAKS: f32 = 0.12;
/// Where the lamps sit, as in `bent.wesl`: front left and right, rear left and right.
const LAMPS: [Vec3; 4] = [
    Vec3::new(-0.6, 0.62, Wreck::LOW.z),
    Vec3::new(0.6, 0.62, Wreck::LOW.z),
    Vec3::new(-0.6, 0.62, Wreck::HIGH.z),
    Vec3::new(0.6, 0.62, Wreck::HIGH.z),
];

/// Which lamps of a car are gone: front left and right, rear left and right.
pub fn broken(wreck: &Wreck) -> [bool; 4] {
    if wreck.version() == 0 {
        return [false; 4];
    }
    LAMPS.map(|at| wreck.folded_at(at).length() > BREAKS)
}

/// The glass of a lamp that has just gone flies off.
pub fn shatter(
    all: AllCars,
    mut cars: Query<&mut Battered>,
    mut shards: Shards,
    mut around: ResMut<Around>,
) {
    for mut hurt in &mut cars {
        let (car, wreck) = all.car(hurt.who);
        let now = broken(wreck);
        if now == hurt.dark {
            continue;
        }
        let was = std::mem::replace(&mut hurt.dark, now);
        for i in (0..4).filter(|&i| now[i] && !was[i]) {
            around.smash.glass += Ears::of(all.yours()).hear(car.pos).0;
            let (origin, turn) = car.model();
            let arm = turn * (LAMPS[i] + wreck.folded_at(LAMPS[i]));
            let going = car.vel + car.ang.cross(arm);
            let out = turn * Vec3::Z * LAMPS[i].z.signum();
            shards.throw(origin + arm, going * 0.6 + out * 1.5, i >= 2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_whole_car_has_all_its_lamps() {
        assert_eq!(broken(&Wreck::new()), [false; 4]);
    }
}
