//! A train across the water: a low rush, its wheels over the gaps in the rails, and its horn.

use crate::dsp::{Glide, LowPass, Noise, Svf};
use std::f32::consts::TAU;

/// The horn's notes: a soft chord, from far away.
const NOTES: [f32; 3] = [311.0, 370.0, 466.0];
/// Pairs of wheels over a gap: seconds from one pair of coaches to the next, and when each knocks.
const COACH: f32 = 0.98;
const KNOCKS: [f32; 4] = [0.0, 0.10, 0.44, 0.54];

pub struct Train {
    rate: f32,
    near: Glide,
    horn: Glide,
    noise: Noise,
    rush: LowPass,
    knock: Svf,
    air: LowPass,
    clock: f32,
    phases: [f32; 3],
}

impl Train {
    pub fn new(rate: f32) -> Self {
        Self {
            rate,
            near: Glide::new(rate, 0.6),
            horn: Glide::new(rate, 0.12),
            noise: Noise::new(1409),
            rush: LowPass::new(rate),
            knock: Svf::new(rate),
            air: LowPass::new(rate),
            clock: 0.0,
            phases: [0.0; 3],
        }
    }

    /// How near it is, 0 to 1, and how loud its horn.
    pub fn next(&mut self, near: f32, horn: f32) -> f32 {
        let (near, horn) = (self.near.next(near), self.horn.next(horn));
        if near < 1e-4 && horn < 1e-4 {
            return 0.0;
        }
        self.clock = (self.clock + 1.0 / self.rate) % COACH;
        let white = self.noise.next();
        let hit: f32 = KNOCKS
            .iter()
            .map(|at| (self.clock - at).rem_euclid(COACH))
            .map(|t| (-t * 38.0).exp())
            .sum();
        let knock = self.knock.next(white * hit, 210.0, 1.6).band;
        let rush = self.rush.next(white, 240.0);
        let mut chord = 0.0;
        for (phase, hz) in self.phases.iter_mut().zip(NOTES) {
            *phase = (*phase + hz / self.rate).fract();
            chord += (*phase * TAU).sin() + 0.35 * (*phase * TAU * 2.0).sin();
        }
        (rush * 0.30 + knock * 0.55) * near + self.air.next(chord, 900.0) * 0.045 * horn
    }
}
