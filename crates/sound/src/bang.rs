//! Fireworks from far off: a soft thud over the water, its echo from the hills, and some crackling.

use crate::dsp::{LowPass, Noise, Svf};
use std::f32::consts::TAU;

const SOUND: f32 = 343.0;
/// Seconds from the thud to its echo.
const BACK: f32 = 1.15;

#[derive(Clone, Copy)]
struct Bang {
    /// Seconds since one hears it; less than 0 while it's on its way.
    age: f32,
    loud: f32,
    pitch: f32,
}

pub struct Bangs {
    rate: f32,
    bangs: [Bang; 8],
    next: usize,
    noise: Noise,
    chance: Noise,
    dull: LowPass,
    crackle: Svf,
    spark: f32,
}

impl Bangs {
    pub fn new(rate: f32) -> Self {
        Self {
            rate,
            bangs: [Bang {
                age: 99.0,
                loud: 0.0,
                pitch: 50.0,
            }; 8],
            next: 0,
            noise: Noise::new(1511),
            chance: Noise::new(1523),
            dull: LowPass::new(rate),
            crackle: Svf::new(rate),
            spark: 0.0,
        }
    }

    /// One bursts this many metres away.
    pub fn bang(&mut self, metres: f32) {
        self.bangs[self.next] = Bang {
            age: -metres / SOUND,
            loud: (400.0 / metres.max(60.0)).min(2.0),
            pitch: 50.0 + 9.0 * self.chance.next(),
        };
        self.next = (self.next + 1) % self.bangs.len();
    }

    pub fn next(&mut self) -> f32 {
        let (mut thud, mut air, mut crackles) = (0.0, 0.0, 0.0f32);
        for bang in &mut self.bangs {
            if bang.age > 4.0 {
                continue;
            }
            bang.age += 1.0 / self.rate;
            for (t, share) in [(bang.age, 1.0), (bang.age - BACK, 0.22)] {
                if t > 0.0 {
                    let loud = bang.loud * share;
                    let rise = (t / 0.006).min(1.0);
                    // It sinks as it fades.
                    let turns = bang.pitch * (t - 0.35 * t * t).min(0.72);
                    thud += (turns * TAU).sin() * rise * (-t * 9.0).exp() * loud;
                    air += rise * (-t * 5.5).exp() * loud;
                }
            }
            let t = bang.age - 0.35;
            if t > 0.0 {
                crackles += (t / 0.2).min(1.0) * (-t * 2.4).exp() * bang.loud;
            }
        }
        if air + crackles < 1e-4 {
            return 0.0;
        }
        self.spark *= 1.0 - 260.0 / self.rate;
        if self.chance.next().abs() < 45.0 / self.rate {
            self.spark = self.chance.next().abs();
        }
        let white = self.noise.next();
        let air = self.dull.next(white, 210.0) * air;
        let crackle = self.crackle.next(white * self.spark, 1900.0, 0.8).band * crackles;
        thud * 0.17 + air * 0.55 + crackle * 0.10
    }
}
