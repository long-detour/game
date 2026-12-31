//! The car in a lake: water flies, foam lies round it, air comes up where it went down. What the
//! water does to the car is in `crates/car/src/water.rs`.

mod waves;

pub use waves::Stirred;

use crate::{
    dents::Shards,
    drive::{Drive, DriveSet},
    marks::Puffs,
    replay::Tape,
    sound::Around,
};
use bevy::prelude::*;
use car::Car;

pub struct LakePlugin;

impl Plugin for LakePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Stirred>()
            .add_systems(Update, splash.after(DriveSet));
    }
}

/// Slower than this it slips in quietly, m/s.
const SLOW: f32 = 1.5;
/// Metres it moves through the water from one spray to the next.
const APART: f32 = 1.6;
/// Seconds from one gulp of air to the next, once it's under.
const GULP: f32 = 0.55;

#[derive(Default)]
struct Since {
    under: f32,
    /// Metres since the last spray, seconds since the last air.
    moved: f32,
    waited: f32,
}

/// The front corner of the car on one side, at the height of the water.
fn corner(car: &Car, side: f32) -> Vec3 {
    let ahead = car.forward().with_y(0.0).normalize_or(Vec3::NEG_Z);
    let right = ahead.cross(Vec3::Y);
    (car.pos + ahead * 1.7 + right * side * 0.8).with_y(car.water.level + 0.05)
}

/// How hard it throws the water about, 0 to 1.
fn hard(car: &Car) -> f32 {
    ((car.vel.length() - SLOW) / 13.0).clamp(0.0, 1.0)
}

fn splash(
    time: Res<Time>,
    (drive, tape): (Res<Drive>, Res<Tape>),
    (mut around, mut lake): (ResMut<Around>, ResMut<Stirred>),
    (mut shards, mut puffs): (Shards, ResMut<Puffs>),
    mut since: Local<Since>,
) {
    let dt = time.delta_secs().min(0.1);
    lake.pass(dt);
    let car = &drive.car;
    let water = &car.water;
    if water.under == 0.0 {
        // Nearly always.
        since.under = 0.0;
        lake.foam = 0.0;
        return;
    }
    if tape.rewound || tape.restarted {
        *since = Since::default();
    }
    let hard = hard(car);
    let enters = since.under == 0.0 && hard > 0.0;
    since.under = water.under;
    since.moved += car.vel.length() * dt;
    since.waited += dt;
    let sinks = water.under > 0.97;
    let wanted = if sinks { 0.45 } else { 0.35 + 0.65 * hard };
    lake.foam += (wanted - lake.foam) * (dt / if wanted > lake.foam { 0.15 } else { 1.5 }).min(1.0);

    if enters {
        // The water stops it a few metres on, and that's where most of it is pushed away.
        lake.splash(car.pos + car.vel * 0.35, hard);
    }
    if enters || (since.moved > APART && hard > 0.05 && !sinks) {
        since.moved = 0.0;
        around.smash.water = around
            .smash
            .water
            .max(if enters { hard } else { hard * 0.6 });
        around.smash.right = 0.0;
        let right = car.forward().cross(Vec3::Y).normalize_or(Vec3::X);
        for side in [-1.0, 1.0] {
            let from = corner(car, side);
            let going = car.vel.with_y(0.0) * 0.55
                + right * side * (1.0 + 4.0 * hard)
                + Vec3::Y * (1.0 + 5.5 * hard);
            shards.drops(from, going, water.level);
            if enters {
                // A sheet of it, lower and wider.
                let low = going.with_y(going.y * 0.55) + right * side * 2.5 * hard;
                shards.drops(from, low, water.level);
                puffs.spray(from, low, hard);
            }
            puffs.spray(from, going * 0.7, hard);
        }
    }
    if sinks && since.waited > GULP {
        since.waited = 0.0;
        around.smash.water = around.smash.water.max(0.16);
        puffs.spray(car.pos.with_y(water.level), Vec3::Y * 0.3, 0.3);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_faster_car_splashes_more_and_a_parked_one_not_at_all() {
        let mut car = Car::new(Vec3::ZERO, Vec3::NEG_Z, Vec3::Y);
        assert_eq!(hard(&car), 0.0);
        car.vel = Vec3::NEG_Z * 8.0;
        let slow = hard(&car);
        car.vel = Vec3::NEG_Z * 20.0;
        assert!(slow > 0.3 && hard(&car) > slow);
        car.water.level = 3.0;
        assert!(corner(&car, 1.0).x > 0.5 && (corner(&car, 1.0).y - 3.05).abs() < 1e-4);
    }
}
