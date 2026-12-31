//! A campfire: a soft roar, and wood that cracks now and then.

use crate::dsp::{Glide, LowPass, Noise, Svf};

pub struct Fire {
    near: Glide,
    roar: LowPass,
    crack: Svf,
    noise: Noise,
    chance: Noise,
    rate: f32,
    /// How loud the last crack still is.
    left: f32,
}

impl Fire {
    pub fn new(rate: f32) -> Self {
        Self {
            near: Glide::new(rate, 0.15),
            roar: LowPass::new(rate),
            crack: Svf::new(rate),
            noise: Noise::new(1201),
            chance: Noise::new(1213),
            rate,
            left: 0.0,
        }
    }

    /// `near` is 1 right beside it and 0 out of earshot.
    pub fn next(&mut self, near: f32) -> f32 {
        let near = self.near.next(near.clamp(0.0, 1.0));
        if near < 1e-4 {
            return 0.0;
        }
        self.left *= 1.0 - 160.0 / self.rate;
        // About nine cracks a second, most of them small.
        if self.chance.next().abs() < 9.0 / self.rate {
            let size = self.chance.next().abs();
            self.left = self.left.max(0.1 + 0.9 * size.powi(4));
        }
        let white = self.noise.next();
        let crack = self.crack.next(white * self.left, 2700.0, 0.9).band;
        (self.roar.next(white, 170.0) * 0.32 + crack * 1.0) * near
    }
}
