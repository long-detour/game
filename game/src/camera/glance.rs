//! When somebody stops for you, you look round at them.

use super::Rig;
use crate::{drive::Drive, traffic::Others};
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

/// They're looked at from this near, in metres.
const NEAR: f32 = 32.0;
/// Radians: at this angle they're in the picture anyway, and farther round than that nobody turns.
const SEEN: f32 = 0.35;
const MOST: f32 = 1.3;
/// Twice so many seconds to get there: gently, so that nobody feels ill.
const EASE: f32 = 0.8;

/// A turn of the view, radians to the right of where it would look by itself.
#[derive(Default)]
pub struct Glance {
    /// Goes there, and `now` follows it, so that it neither starts nor ends with a jerk.
    going: f32,
    pub now: f32,
}

impl Glance {
    fn step(&mut self, wanted: f32, dt: f32) {
        let ease = 1.0 - (-dt / EASE).exp();
        self.going += (wanted - self.going) * ease;
        self.now += (self.going - self.now) * ease;
    }
}

/// How far to turn for somebody who is there, `way` being where they are from here.
fn turn(heading: f32, way: Vec3) -> f32 {
    let aside = (way.x.atan2(-way.z) - heading + PI).rem_euclid(TAU) - PI;
    aside.signum() * (aside.abs() - SEEN).clamp(0.0, MOST)
}

pub fn glance(drive: Res<Drive>, others: Res<Others>, time: Res<Time>, mut rig: ResMut<Rig>) {
    let ahead = drive.car.forward();
    let heading = rig.heading.unwrap_or(ahead.x.atan2(-ahead.z));
    let way = others.0.helper().map(|other| other.car.pos - drive.car.pos);
    let wanted = way
        .filter(|way| way.length() < NEAR)
        .map_or(0.0, |way| turn(heading, way));
    if rig.heading.is_none() {
        // The first frame: it looks there already.
        (rig.glance.going, rig.glance.now) = (wanted, wanted);
    }
    rig.glance.step(wanted, time.delta_secs().min(0.1));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_turns_gently_to_the_right_side() {
        // Looking along -Z: +X is to the right.
        assert!(turn(0.0, Vec3::new(16.0, 0.0, -5.0)) > 0.7);
        assert!(turn(0.0, Vec3::new(-16.0, 0.0, -5.0)) < -0.7);
        assert_eq!(turn(0.0, Vec3::new(2.0, 0.0, -20.0)), 0.0);
        let (mut glance, dt) = (Glance::default(), 1.0 / 60.0);
        let (mut most, mut sudden, mut speed) = (0.0f32, 0.0f32, 0.0);
        for _ in 0..600 {
            let before = glance.now;
            glance.step(MOST, dt);
            let now = (glance.now - before).to_degrees() / dt;
            sudden = sudden.max((now - speed).abs() / dt);
            (most, speed) = (most.max(now), now);
        }
        println!("at most {most:.0} degrees/s, {sudden:.0} degrees/s2");
        // What the chase camera is held to as well.
        assert!(most < 45.0 && sudden < 140.0 && (glance.now - MOST).abs() < 0.01);
    }
}
