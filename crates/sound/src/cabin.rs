//! What it sounds like from the driver's seat: the world outside is dulled, the rain drums on the
//! roof, and the wipers sweep in front of you.

use crate::{
    Around,
    dsp::{Glide, LowPass, Noise, Svf},
};
use std::f32::consts::TAU;

/// Seconds that a wiper takes to go up and come back, as in the game's `look/glass.rs`.
const SWEEP: f32 = 1.3;
/// Above this many Hz the windows keep the noise out.
const WINDOWS: f32 = 1300.0;

pub struct Cabin {
    inside: Glide,
    walls: [LowPass; 2],
    wiper: Wiper,
}

impl Cabin {
    pub fn new(rate: f32) -> Self {
        Self {
            inside: Glide::new(rate, 0.12),
            walls: [LowPass::new(rate), LowPass::new(rate)],
            wiper: Wiper::new(rate),
        }
    }

    pub fn set(&mut self, now: &Around) {
        self.wiper.set(now.wiper);
    }

    /// What of the sounds outside comes in, and what there's to hear of the car itself.
    pub fn next(&mut self, outside: [f32; 2], now: &Around) -> [f32; 2] {
        let inside = self.inside.next(now.inside.clamp(0.0, 1.0));
        let wiper = self.wiper.next() * (0.12 + 0.88 * inside);
        let mut out = outside;
        for (out, wall) in out.iter_mut().zip(&mut self.walls) {
            let dull = wall.next(*out, WINDOWS) * 1.12;
            *out += (dull - *out) * inside * 0.85;
            *out += wiper;
        }
        out
    }
}

/// Rubber over wet glass: a swish up and another back, and a soft knock where it turns.
struct Wiper {
    rate: f32,
    /// Counted in sweeps, as the game does; from 1 on it rests.
    at: f32,
    told: f32,
    noise: Noise,
    rubber: Svf,
}

impl Wiper {
    fn new(rate: f32) -> Self {
        Self {
            rate,
            at: 1.0,
            told: 99.0,
            noise: Noise::new(907),
            rubber: Svf::new(rate),
        }
    }

    fn set(&mut self, at: f32) {
        if at < self.told && at < 1.0 {
            self.at = at.max(0.0);
        }
        self.told = at;
    }

    fn next(&mut self) -> f32 {
        if self.at >= 1.0 {
            return 0.0;
        }
        self.at += 1.0 / SWEEP / self.rate;
        // Fastest in the middle, still where it turns.
        let fast = (self.at * TAU).sin().abs();
        // Coming back it's a little lower.
        let hz = if self.at < 0.5 { 760.0 } else { 640.0 } + 520.0 * fast;
        let swish = self.rubber.next(self.noise.next(), hz, 1.1).band * fast * fast.sqrt();
        let turned = (self.at - 0.5).max(0.0) * SWEEP;
        let knock = if turned > 0.0 {
            (turned * 95.0 * TAU).sin() * (-turned / 0.018).exp()
        } else {
            0.0
        };
        swish * 0.36 + knock * 0.10
    }
}
