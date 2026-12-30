//! Small building blocks: noise, smoothing, filters, a delay line.

use std::f32::consts::{PI, TAU};

/// White noise, -1..1.
pub struct Noise(u32);

impl Noise {
    pub fn new(seed: u32) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9) | 1)
    }

    pub fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
}

/// Follows a value that arrives in steps, once a frame, without the steps being heard.
pub struct Glide {
    value: f32,
    k: f32,
}

impl Glide {
    pub fn new(rate: f32, seconds: f32) -> Self {
        Self {
            value: 0.0,
            k: 1.0 - (-1.0 / (seconds * rate)).exp(),
        }
    }

    pub fn next(&mut self, target: f32) -> f32 {
        self.value += (target - self.value) * self.k;
        self.value
    }
}

/// 6 dB an octave.
pub struct LowPass {
    rate: f32,
    y: f32,
}

impl LowPass {
    pub fn new(rate: f32) -> Self {
        Self { rate, y: 0.0 }
    }

    pub fn next(&mut self, x: f32, hz: f32) -> f32 {
        let w = TAU * hz / self.rate;
        self.y += (x - self.y) * (w / (1.0 + w));
        self.y
    }
}

/// A two-pole filter whose pitch can move every sample (Simper's state variable filter).
pub struct Svf {
    rate: f32,
    a: f32,
    b: f32,
}

pub struct SvfOut {
    pub low: f32,
    /// Peaks at 1 whatever the sharpness.
    pub band: f32,
}

impl Svf {
    pub fn new(rate: f32) -> Self {
        Self {
            rate,
            a: 0.0,
            b: 0.0,
        }
    }

    pub fn next(&mut self, x: f32, hz: f32, q: f32) -> SvfOut {
        let w = PI * (hz / self.rate).min(0.45);
        // tan(w), near enough below a third of the sample rate.
        let g = w * (1.0 + w * w * (1.0 / 3.0 + w * w * 0.133));
        let k = 1.0 / q;
        let a1 = 1.0 / (1.0 + g * (g + k));
        let v3 = x - self.b;
        let v1 = a1 * (self.a + g * v3);
        let v2 = self.b + g * v1;
        self.a = 2.0 * v1 - self.a;
        self.b = 2.0 * v2 - self.b;
        SvfOut {
            low: v2,
            band: v1 * k,
        }
    }
}

/// Sound that comes back later: a pipe.
pub struct Delay {
    line: Vec<f32>,
    at: usize,
}

impl Delay {
    pub fn new(rate: f32, seconds: f32) -> Self {
        Self {
            line: vec![0.0; ((rate * seconds) as usize).max(1)],
            at: 0,
        }
    }

    pub fn read(&self) -> f32 {
        self.line[self.at]
    }

    pub fn write(&mut self, x: f32) {
        self.line[self.at] = x;
        self.at = (self.at + 1) % self.line.len();
    }
}
