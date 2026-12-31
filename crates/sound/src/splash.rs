//! Water that's struck: a dull blow, a rush of spray that falls back, and bubbles afterwards.

use crate::dsp::{LowPass, Noise, Svf};
use std::f32::consts::TAU;

pub struct Splash {
    rate: f32,
    /// How much of the blow and of the falling spray is still to come, 0 to 1.
    blow: f32,
    spray: f32,
    deep: LowPass,
    gust: LowPass,
    rush: Svf,
    /// One bubble at a time: how loud, how old in seconds, and its pitch.
    bubble: (f32, f32, f32),
}

/// Below this nothing is heard.
const QUIET: f32 = 1e-4;

impl Splash {
    pub fn new(rate: f32) -> Self {
        Self {
            rate,
            blow: 0.0,
            spray: 0.0,
            deep: LowPass::new(rate),
            gust: LowPass::new(rate),
            rush: Svf::new(rate),
            bubble: (0.0, 0.0, 300.0),
        }
    }

    pub fn strike(&mut self, hard: f32) {
        let hard = hard.clamp(0.0, 1.0);
        self.blow = self.blow.max(hard * hard);
        self.spray = self.spray.max(hard);
    }

    pub fn next(&mut self, noise: &mut Noise) -> f32 {
        if self.spray < QUIET {
            return 0.0;
        }
        self.blow *= 1.0 - 1.0 / (0.09 * self.rate);
        self.spray *= 1.0 - 1.0 / (0.42 * self.rate);
        let blow = self.deep.next(noise.next(), 170.0) * self.blow * 7.0;
        let uneven = (0.7 + 7.0 * self.gust.next(noise.next(), 20.0)).clamp(0.2, 1.5);
        // The big drops fall back first, the fine ones last.
        let pitch = 700.0 + 1300.0 * (1.0 - self.spray);
        let rush = self.rush.next(noise.next(), pitch, 0.6).band * uneven * self.spray * 0.75;
        blow + rush + self.bubbles(noise)
    }

    /// Air in water rings, higher as it comes up.
    fn bubbles(&mut self, noise: &mut Noise) -> f32 {
        let (loud, age, hz) = &mut self.bubble;
        *age += 1.0 / self.rate;
        if *age > 0.07 {
            let any = noise.next() * 0.5 + 0.5;
            (*loud, *age, *hz) = (self.spray * any * 0.28, 0.0, 220.0 + 500.0 * any * any);
        }
        (*age * *hz * (1.0 + 4.0 * *age) * TAU).sin() * (-*age / 0.018).exp() * *loud
    }
}
