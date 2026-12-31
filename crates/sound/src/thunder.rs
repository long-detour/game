//! Thunder: how it sounds from near and from far.

use crate::{
    around::SOUND,
    dsp::{LowPass, Noise, Svf},
};

/// A crack if it's close, then the rest of the long flash arriving, rolling.
pub struct Thunder {
    rate: f32,
    /// Seconds since it reached you; before that, negative.
    pub age: f32,
    metres: f32,
    noise: Noise,
    /// The rolls: when each peaks and how loud it is.
    rolls: [(f32, f32); 6],
    low: [[LowPass; 2]; 2],
    crack: Svf,
}

impl Thunder {
    pub fn new(rate: f32, seed: u32) -> Self {
        Self {
            rate,
            age: 99.0,
            metres: 1000.0,
            noise: Noise::new(seed),
            rolls: [(0.0, 0.0); 6],
            low: std::array::from_fn(|_| std::array::from_fn(|_| LowPass::new(rate))),
            crack: Svf::new(rate),
        }
    }

    pub fn strike(&mut self, metres: f32) {
        (self.age, self.metres) = (-metres / SOUND, metres);
        let mut at = 0.0;
        for (i, roll) in self.rolls.iter_mut().enumerate() {
            let chance = self.noise.next().abs();
            *roll = (at, (0.5 + 0.5 * chance) * 0.82f32.powi(i as i32));
            at += 0.25 + 1.1 * self.noise.next().abs();
        }
    }

    pub fn next(&mut self) -> [f32; 2] {
        if self.age > 12.0 {
            return [0.0; 2];
        }
        self.age += 1.0 / self.rate;
        let t = self.age;
        if t < 0.0 {
            return [0.0; 2];
        }
        let near = (300.0 / self.metres).min(1.0);
        let swell: f32 = self
            .rolls
            .iter()
            .filter(|(at, _)| t > *at)
            .map(|(at, loud)| {
                let t = t - at;
                // It comes suddenly from close by, and softly from far off.
                (t / (0.02 + 0.25 * (1.0 - near))).min(1.0) * (-t * 1.1).exp() * loud
            })
            .sum();
        // The air keeps the high part of what comes from far away.
        let hz = 90.0 + 420.0 * near;
        let loud = 5.5 * (400.0 / (self.metres + 250.0)).powf(0.35);
        let crack = self.crack.next(self.noise.next(), 1900.0, 0.5).band
            * (-t * 9.0).exp()
            * (t * 300.0).min(1.0)
            * near
            * near
            * 0.6;
        let noise = &mut self.noise;
        self.low.each_mut().map(|[a, b]| {
            let x = a.next(noise.next(), hz);
            b.next(x, hz * 1.5) * swell * loud + crack
        })
    }
}
