//! A car's door: the latch lets go, somebody gets in or out, and it falls shut.

use crate::{
    Around,
    dsp::{Noise, Svf},
};
use std::f32::consts::TAU;

/// Seconds from opening to when it's shut again.
const SHUTS: f32 = 0.75;

pub struct Door {
    rate: f32,
    age: f32,
    loud: f32,
    noise: Noise,
    latch: Svf,
    panel: Svf,
}

/// It starts at 0 and is quickly gone.
fn knock(t: f32, lasts: f32) -> f32 {
    if t < 0.0 {
        0.0
    } else {
        (t / 0.0015).min(1.0) * (-t / lasts).exp()
    }
}

impl Door {
    pub fn new(rate: f32) -> Self {
        Self {
            rate,
            age: 9.0,
            loud: 0.0,
            noise: Noise::new(907),
            latch: Svf::new(rate),
            panel: Svf::new(rate),
        }
    }

    pub fn set(&mut self, now: &Around) {
        if now.door > 0.0 {
            (self.age, self.loud) = (0.0, now.door.min(1.0));
        }
    }

    pub fn next(&mut self) -> f32 {
        let t = self.age;
        if t > SHUTS + 0.8 {
            return 0.0;
        }
        self.age += 1.0 / self.rate;
        let shut = t - SHUTS;
        let white = self.noise.next();
        // The handle and the latch: metal on metal, twice each time.
        let click = 0.6 * knock(t, 0.006)
            + knock(t - 0.055, 0.009)
            + 0.8 * knock(shut, 0.007)
            + 0.5 * knock(shut - 0.028, 0.010);
        let latch = self.latch.next(white * click, 2100.0, 2.5).band;
        // Sheet metal with felt behind it, and the air it pushes out of the car.
        let panel = self.panel.next(white, 260.0, 1.2).low * knock(shut, 0.045);
        let deep = (shut.max(0.0) * TAU * (62.0 + 34.0 * (-shut.max(0.0) / 0.03).exp())).sin()
            * knock(shut, 0.075);
        (3.2 * latch + 0.55 * panel + 0.34 * deep) * self.loud
    }
}
