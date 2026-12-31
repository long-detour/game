//! A lake in the evening: small waves that run up the shore, and at night a loon, far out, and
//! another one that answers.

use crate::dsp::{Delay, Glide, LowPass, Noise, Svf};
use std::f32::consts::TAU;

pub struct Lake {
    near: Glide,
    laps: [Lap; 3],
    loons: Loons,
}

impl Lake {
    pub fn new(rate: f32) -> Self {
        Self {
            near: Glide::new(rate, 0.4),
            laps: [
                Lap::new(rate, 1301, 0.25),
                Lap::new(rate, 1319, 0.75),
                Lap::new(rate, 1361, 0.5),
            ],
            loons: Loons::new(rate),
        }
    }

    /// `near` is 1 at the water's edge and 0 out of earshot; `night` is 0 to 1.
    pub fn next(&mut self, near: f32, night: f32) -> [f32; 2] {
        let near = self.near.next(near.clamp(0.0, 1.0));
        if near < 1e-4 {
            return [0.0; 2];
        }
        let mut out = self.loons.next(night > 0.6);
        // One hears them from farther off than the waves.
        out = out.map(|side| side * near.sqrt());
        for lap in &mut self.laps {
            let sound = lap.next() * near;
            out[0] += sound * (1.0 - lap.right);
            out[1] += sound * lap.right;
        }
        out
    }
}

/// Waves at one spot of the shore: each swells, breaks softly with a few bubbles, and runs back.
struct Lap {
    rate: f32,
    right: f32,
    noise: Noise,
    chance: Noise,
    /// Seconds since this wave began, how long it is, and how big.
    age: f32,
    long: f32,
    size: f32,
    wash: Svf,
    gurgle: Svf,
    /// The bubble that's sounding: how loud it still is, and its pitch.
    bubble: (f32, f32),
}

impl Lap {
    fn new(rate: f32, seed: u32, right: f32) -> Self {
        Self {
            rate,
            right,
            noise: Noise::new(seed),
            chance: Noise::new(seed + 7),
            age: 0.0,
            long: 1.5 + right,
            size: 0.6,
            wash: Svf::new(rate),
            gurgle: Svf::new(rate),
            bubble: (0.0, 500.0),
        }
    }

    fn next(&mut self) -> f32 {
        self.age += 1.0 / self.rate;
        if self.age > self.long {
            self.age = 0.0;
            self.long = 2.3 + 1.1 * self.chance.next();
            self.size = 0.65 + 0.35 * self.chance.next();
        }
        let t = self.age / self.long;
        // Up within a third of the time, and slowly back.
        let swell = (t / 0.3).min((1.0 - t) / 0.7).clamp(0.0, 1.0);
        let swell = swell * swell * self.size;
        let white = self.noise.next();
        let wash = self.wash.next(white, 380.0 + 900.0 * swell, 0.6).band;
        if swell > 0.2 && self.chance.next().abs() < 14.0 * swell / self.rate {
            self.bubble = (
                0.4 + 0.6 * self.chance.next().abs(),
                520.0 + 260.0 * self.chance.next(),
            );
        }
        self.bubble.0 *= 1.0 - 32.0 / self.rate;
        // It rises as it empties.
        self.bubble.1 *= 1.0 + 5.0 / self.rate;
        let gurgle = self
            .gurgle
            .next(white * self.bubble.0, self.bubble.1, 9.0)
            .band;
        wash * swell * 0.14 + gurgle * 0.24
    }
}

/// How the loon's call goes: seconds, and Hz at that moment. Low, up, long, and down again.
const CALL: [(f32, f32); 6] = [
    (0.0, 610.0),
    (0.35, 640.0),
    (0.62, 960.0),
    (1.75, 985.0),
    (2.0, 800.0),
    (2.7, 770.0),
];

/// Two of them. The far shore answers both.
struct Loons {
    rate: f32,
    /// Seconds until the next call begins; below 0 one is on.
    wait: f32,
    /// 0 the one that calls first, 1 the one that answers.
    who: usize,
    phase: f32,
    chance: Noise,
    echo: Delay,
    dull: LowPass,
}

impl Loons {
    fn new(rate: f32) -> Self {
        Self {
            rate,
            wait: 9.0,
            who: 0,
            phase: 0.0,
            chance: Noise::new(1409),
            echo: Delay::new(rate, 0.61),
            dull: LowPass::new(rate),
        }
    }

    fn next(&mut self, night: bool) -> [f32; 2] {
        // By day none begins, but a call that's on goes to its end.
        if night || self.wait <= 0.0 {
            self.wait -= 1.0 / self.rate;
        }
        let mut call = 0.0;
        if self.wait <= 0.0 {
            let t = -self.wait;
            let last = CALL[CALL.len() - 1].0;
            if t >= last {
                self.wait = if self.who == 0 && self.chance.next() > -0.4 {
                    self.who = 1;
                    1.6
                } else {
                    self.who = 0;
                    52.0 + 20.0 * self.chance.next()
                };
            } else {
                call = self.sing(t) * ((t / 0.15).min((last - t) / 0.5)).clamp(0.0, 1.0);
            }
        }
        let back = self.echo.read();
        let dull = self.dull.next(call + back * 0.45, 1200.0);
        self.echo.write(dull);
        let (left, loud) = if self.who == 0 {
            (0.7, 0.022)
        } else {
            (0.35, 0.012)
        };
        [
            (call * left + back * 0.40) * loud,
            (call * (1.0 - left) + back * 0.50) * loud,
        ]
    }

    fn sing(&mut self, t: f32) -> f32 {
        let i = CALL.iter().rposition(|&(at, _)| at <= t).unwrap_or(0);
        let ((t0, low), (t1, high)) = (CALL[i], CALL[(i + 1).min(CALL.len() - 1)]);
        let k = ((t - t0) / (t1 - t0).max(0.01)).clamp(0.0, 1.0);
        let hz = low + (high - low) * k * k * (3.0 - 2.0 * k);
        // The other one is bigger.
        let hz = if self.who == 0 { hz } else { hz * 0.89 } * (1.0 + 0.004 * (t * 33.0).sin());
        self.phase = (self.phase + hz / self.rate).fract();
        let turn = self.phase * TAU;
        turn.sin() + 0.10 * (2.0 * turn).sin() + 0.05 * (3.0 * turn).sin()
    }
}
