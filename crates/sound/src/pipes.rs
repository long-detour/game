//! What comes out of the exhaust besides the engine's note: the boost's roar, as long as its blue
//! flame burns, and a bang with each orange one, with a few crackles after it.

use crate::{
    Drive,
    dsp::{Glide, LowPass, Noise, Svf},
};
use std::f32::consts::TAU;

/// Crackles after a bang, seconds: fewer and fewer.
const CRACKLES: f32 = 0.55;

/// One of the two pipes.
struct Pipe {
    noise: Noise,
    deep: Svf,
    roar: Svf,
    jet: Svf,
    body: Svf,
    snap: Svf,
    /// How much still bangs, and how much crackles.
    bang: f32,
    crack: f32,
}

impl Pipe {
    fn new(rate: f32, seed: u32) -> Self {
        Self {
            noise: Noise::new(seed),
            deep: Svf::new(rate),
            roar: Svf::new(rate),
            jet: Svf::new(rate),
            body: Svf::new(rate),
            snap: Svf::new(rate),
            bang: 0.0,
            crack: 0.0,
        }
    }
}

pub struct Pipes {
    rate: f32,
    sides: [Pipe; 2],
    pushed: Glide,
    /// The kick when the boost sets in, seconds ago.
    kick: f32,
    was_on: bool,
    flutter: LowPass,
    /// Seconds since the last bang, and how strong that was.
    since: f32,
    strong: f32,
}

impl Pipes {
    pub fn new(rate: f32) -> Self {
        Self {
            rate,
            sides: [Pipe::new(rate, 1201), Pipe::new(rate, 1213)],
            pushed: Glide::new(rate, 0.05),
            kick: 9.0,
            was_on: false,
            flutter: LowPass::new(rate),
            since: 9.0,
            strong: 0.0,
        }
    }

    /// An orange flame bursts out, 0..1 strong.
    pub fn burst(&mut self, strong: f32) {
        self.since = 0.0;
        self.strong = strong.clamp(0.0, 1.0);
        for side in &mut self.sides {
            side.bang = self.strong;
        }
    }

    pub fn next(&mut self, drive: &Drive) -> [f32; 2] {
        let on = drive.pushed > 0.3;
        if on && !self.was_on {
            self.kick = 0.0;
        }
        self.was_on = on;
        let pushed = self.pushed.next(drive.pushed.clamp(0.0, 1.0));
        self.since += 1.0 / self.rate;
        self.kick += 1.0 / self.rate;
        if pushed < 1e-3 && self.since > 1.5 && self.kick > 1.5 {
            return [0.0; 2];
        }
        let crackles = self.strong * (1.0 - self.since / CRACKLES).max(0.0);
        // A flame isn't steady.
        let first = self.sides[0].noise.next();
        let flutter = 1.0 + 7.0 * self.flutter.next(first, 24.0);
        let thud = (TAU * (46.0 * self.kick + 1.6 * (1.0 - (-self.kick / 0.05).exp()))).sin()
            * (-self.kick / 0.16).exp()
            * (self.kick / 0.004).min(1.0);
        let (rate, boom) = (self.rate, 0.55 * thud);
        self.sides
            .each_mut()
            .map(|side| side.next(rate, pushed * flutter, crackles) + boom)
    }
}

impl Pipe {
    fn next(&mut self, rate: f32, pushed: f32, crackles: f32) -> f32 {
        let hiss = self.noise.next();
        let roar = if pushed.abs() < 1e-4 {
            0.0
        } else {
            let deep = self.deep.next(hiss, 95.0, 1.0).band;
            let roar = self.roar.next(hiss, 420.0, 0.7).band;
            let jet = self.jet.next(hiss, 1900.0 + 700.0 * pushed, 0.8).band;
            ((deep * 2.6 + roar * 1.3) * 1.6).tanh() * 0.24 + jet * 0.035
        };
        // Each crackle is a small bang of its own.
        if crackles > 0.0 && self.noise.next() > 1.0 - 64.0 / rate {
            self.crack = self
                .crack
                .max(crackles * (0.35 + 0.3 * self.noise.next().abs()));
        }
        self.bang *= 1.0 - 26.0 / rate;
        self.crack *= 1.0 - 110.0 / rate;
        let blast = hiss * (self.bang * self.bang * 2.2 + self.crack);
        let body = self.body.next(blast, 165.0, 0.9).low * 3.2;
        let snap = self.snap.next(blast, 1500.0, 0.6).band;
        roar * 1.3 * pushed + (body * 1.5 + snap * 0.8).tanh() * 0.8
    }
}
