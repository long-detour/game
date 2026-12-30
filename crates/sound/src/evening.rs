//! What you hear once you stop: crickets in the grass and wind in the trees.

use crate::{
    Drive,
    dsp::{Glide, LowPass, Noise, Svf},
};
use std::f32::consts::TAU;

/// One cricket: a few quick pulses of one high note, a rest, and again.
struct Cricket {
    pitch: f32,
    /// Seconds from one chirp to the next.
    every: f32,
    /// -1 left, 1 right.
    side: f32,
    loud: f32,
    phase: f32,
    time: f32,
}

pub struct Evening {
    rate: f32,
    crickets: [Cricket; 5],
    noise: [Noise; 2],
    leaves: [Svf; 2],
    swell: LowPass,
    swell_noise: Noise,
    quiet: Glide,
}

impl Evening {
    pub fn new(rate: f32) -> Self {
        let cricket = |pitch, every, side, loud, time| Cricket {
            pitch,
            every,
            side,
            loud,
            phase: 0.0,
            time,
        };
        Self {
            rate,
            crickets: [
                cricket(4180.0, 0.62, -0.7, 1.0, 0.0),
                cricket(4420.0, 0.71, 0.8, 0.8, 0.3),
                cricket(3890.0, 0.83, 0.3, 0.5, 0.5),
                cricket(4610.0, 0.58, -0.3, 0.35, 0.1),
                cricket(4050.0, 1.07, 0.95, 0.3, 0.7),
            ],
            noise: [Noise::new(81), Noise::new(83)],
            leaves: [Svf::new(rate), Svf::new(rate)],
            swell: LowPass::new(rate),
            swell_noise: Noise::new(87),
            quiet: Glide::new(rate, 0.8),
        }
    }

    pub fn next(&mut self, drive: &Drive) -> [f32; 2] {
        // The car drowns it from about 40 km/h.
        let near = (1.0 - drive.speed / 11.0).clamp(0.0, 1.0);
        let quiet = self.quiet.next(near * near);
        if quiet < 0.001 {
            return [0.0; 2];
        }
        let mut out = [0.0; 2];
        for c in &mut self.crickets {
            c.time += 1.0 / self.rate;
            if c.time > c.every {
                c.time -= c.every;
            }
            // Four pulses, 28 a second.
            let pulse = c.time * 28.0;
            if pulse < 4.0 {
                c.phase = (c.phase + c.pitch / self.rate).fract();
                let shape = (pulse.fract() * TAU * 0.5).sin().powi(2);
                let sound = (c.phase * TAU).sin() * shape * c.loud * 0.011;
                out[0] += sound * (1.0 - c.side) * 0.5;
                out[1] += sound * (1.0 + c.side) * 0.5;
            }
        }
        let swell = self.swell.next(self.swell_noise.next(), 0.25) * 110.0;
        let breeze = 0.020 * (1.0 + swell.clamp(-0.7, 0.9));
        for ((out, noise), leaves) in out.iter_mut().zip(&mut self.noise).zip(&mut self.leaves) {
            *out += leaves.next(noise.next(), 1500.0, 0.5).band * breeze;
        }
        out.map(|side| side * quiet)
    }
}
