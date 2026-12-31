//! Small things that ring: the bell over the café's door, and a cup put down on its saucer.

use crate::Around;
use std::f32::consts::TAU;

/// Each: (how high, how loud, seconds it rings), a few that ring together.
type Tones = [(f32, f32, f32); 4];
const BELL: Tones = [
    (2093.0, 1.0, 0.55),
    (5650.0, 0.35, 0.22),
    (2110.0, 0.6, 0.50),
    (8900.0, 0.15, 0.08),
];
const CUP: Tones = [
    (3150.0, 0.7, 0.045),
    (4870.0, 0.6, 0.035),
    (7300.0, 0.4, 0.020),
    (410.0, 0.8, 0.018),
];

pub struct Ting {
    rate: f32,
    age: f32,
    tones: Tones,
    /// It's struck a second time after so many seconds, softer.
    again: f32,
    loud: f32,
}

impl Ting {
    pub fn new(rate: f32) -> Self {
        Self {
            rate,
            age: 9.0,
            tones: BELL,
            again: 0.0,
            loud: 0.0,
        }
    }

    pub fn set(&mut self, now: &Around) {
        if now.ting <= 0.0 || now.ting >= 3.0 {
            return;
        }
        self.age = 0.0;
        (self.tones, self.again, self.loud) = if now.ting < 1.5 {
            (BELL, 0.16, 0.050)
        } else {
            (CUP, 0.055, 0.085)
        };
    }

    pub fn next(&mut self) -> f32 {
        if self.age > 4.0 {
            return 0.0;
        }
        self.age += 1.0 / self.rate;
        let struck = |t: f32| -> f32 {
            if t < 0.0 {
                return 0.0;
            }
            let ring = |&(hz, loud, lasts): &(f32, f32, f32)| {
                (t * hz * TAU).sin() * loud * (-t / lasts).exp()
            };
            self.tones.iter().map(ring).sum::<f32>() * (t / 0.0008).min(1.0)
        };
        (struck(self.age) + 0.6 * struck(self.age - self.again)) * self.loud
    }
}
