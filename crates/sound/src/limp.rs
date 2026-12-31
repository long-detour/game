//! Metal that rubs on a tyre after a crash: once round for each turn of the wheel, as no bent
//! wheel runs true. Slowly it's shh, shh, shh; fast it's a flutter.

use crate::{
    Drive,
    dsp::{Glide, Noise, Svf},
};

/// Metres to one turn of a wheel.
const ROUND: f32 = 2.0;
/// Below this nothing is heard.
const QUIET: f32 = 1e-4;

pub struct Limp {
    rate: f32,
    noise: Noise,
    turn: f32,
    loud: Glide,
    rubber: Svf,
    metal: Svf,
}

impl Limp {
    pub fn new(rate: f32) -> Self {
        Self {
            rate,
            noise: Noise::new(811),
            turn: 0.0,
            loud: Glide::new(rate, 0.08),
            rubber: Svf::new(rate),
            metal: Svf::new(rate),
        }
    }

    pub fn next(&mut self, drive: &Drive) -> f32 {
        // It needs the wheel to turn, and doesn't get louder for ever.
        let wanted = drive.rub.clamp(0.0, 1.0).sqrt() * (drive.speed / 9.0).min(1.0);
        let loud = self.loud.next(wanted);
        if loud < QUIET {
            return 0.0;
        }
        self.turn = (self.turn + drive.speed / ROUND / self.rate).fract();
        // It presses hardest once a turn. Rubbing hard, it never quite lets go.
        let press = (0.5 + 0.5 * (self.turn * std::f32::consts::TAU).cos()).powi(3);
        let press = press.max(0.25 * drive.rub);
        let hoarse = self.noise.next();
        let rubber = self.rubber.next(hoarse, 620.0 + 260.0 * press, 1.3).band;
        let metal = self.metal.next(hoarse, 2350.0, 7.0).band;
        (rubber + 0.45 * metal * press) * press * loud * 0.75
    }
}
