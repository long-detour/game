//! The ring of waves that runs out from a splash. `ring` in `water.wesl` draws the same one, so
//! what floats rocks when the wave you see gets there.

use bevy::prelude::*;

/// Metres from crest to crest, as a turn: 2 pi / 3.2.
const TURNS: f32 = 1.96;
/// Metres a second.
const SPEED: f32 = 2.6;
/// How long the group of waves is, metres, and how far it stays behind its front.
const LONG: f32 = 3.0;
/// Metres up and down, close to a hard splash.
const HIGH: f32 = 0.30;
/// Seconds until it has run out; there's nothing to see any more.
const LASTS: f32 = 30.0;

/// The water that a car has stirred up.
#[derive(Resource, Default, Clone, Copy)]
pub struct Stirred {
    /// How white it is round the car, 0 to 1: `water.wesl` draws it.
    pub foam: f32,
    /// Where something fell in, how many seconds ago, and how hard, 0 to 1.
    at: Vec2,
    age: f32,
    hard: f32,
}

impl Stirred {
    pub fn splash(&mut self, at: Vec3, hard: f32) {
        (self.at, self.age, self.hard) = (at.xz(), 0.0, hard);
    }

    pub fn pass(&mut self, dt: f32) {
        if self.hard > 0.0 {
            self.age += dt;
            if self.age > LASTS {
                self.hard = 0.0;
            }
        }
    }

    /// For the shader: where, how far the ring has run, and how high it is there.
    pub fn ring(&self) -> [f32; 4] {
        let high = self.hard * HIGH * (-self.age / 11.0).exp();
        [self.at.x, self.at.y, self.age * SPEED, high]
    }

    /// How high the ring lifts something that floats here, and how the water slopes: metres up for
    /// a metre along x and along z.
    pub fn lifts(&self, p: Vec3) -> (f32, Vec2) {
        let [x, z, front, high] = self.ring();
        if high == 0.0 {
            return (0.0, Vec2::ZERO);
        }
        let away = p.xz() - Vec2::new(x, z);
        let far = away.length();
        let behind = far - front;
        let group = (-((behind + LONG) / LONG).powi(2)).exp() * high / (1.0 + far * 0.2).sqrt();
        let (sin, cos) = (behind * TURNS).sin_cos();
        (group * sin, away.normalize_or_zero() * group * TURNS * cos)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ring_runs_out_and_is_gone() {
        let mut lake = Stirred::default();
        let buoy = Vec3::new(20.0, 0.0, 0.0);
        assert_eq!(lake.lifts(buoy).0, 0.0);
        lake.splash(Vec3::ZERO, 1.0);
        let mut most = (0.0f32, 0.0);
        for i in 0..40 * 60 {
            lake.pass(1.0 / 60.0);
            let high = lake.lifts(buoy).0.abs();
            if high > most.0 {
                most = (high, i as f32 / 60.0);
            }
        }
        println!("{:.3} m high, after {:.1} s", most.0, most.1);
        assert!((0.01..HIGH).contains(&most.0));
        assert!((7.0..12.0).contains(&most.1), "20 m at 2.6 m/s");
        assert_eq!(lake.ring()[3], 0.0);
    }
}
