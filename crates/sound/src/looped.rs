//! A car's engine played from loops (`revs.rs`): the pickup's big V8 with a pipe for each bank of
//! cylinders, one on your left and one on your right, and the other cars' straight six. The air it
//! sucks in and its unrest are made here.

use crate::{
    Drive,
    dsp::{Glide, LowPass, Noise, Svf},
    revs::Revs,
};

/// What a car has under its bonnet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Six,
    V8,
}

/// How an engine is played, whichever loops it has.
struct Voice {
    /// How loud it is, dB, at so many revs: pulling, and with the foot lifted.
    loud: [(f32, f32, f32); 5],
    /// How far the two pipes are apart: 0.6 would be each in an ear of its own.
    apart: f32,
    /// How unevenly it idles.
    uneven: f32,
    idle: f32,
    redline: f32,
    /// The pitch its intake growls at, Hz, standing and how much more at the red line.
    growl: (f32, f32),
}

const V8: Voice = Voice {
    loud: [
        (700.0, -1.7, -1.7),
        (1500.0, -2.7, -3.7),
        (3000.0, -2.7, -4.2),
        (4500.0, -3.7, -4.2),
        (6000.0, -3.7, -4.2),
    ],
    apart: 0.38,
    uneven: 9.0,
    idle: 700.0,
    redline: 6000.0,
    growl: (330.0, 420.0),
};

const SIX: Voice = Voice {
    loud: [
        (900.0, -2.2, -2.2),
        (2000.0, -2.7, -4.2),
        (3500.0, -2.7, -4.7),
        (5000.0, -2.7, -4.7),
        (6800.0, -1.7, -4.2),
    ],
    apart: 0.30,
    uneven: 4.0,
    idle: 900.0,
    redline: 6800.0,
    growl: (420.0, 560.0),
};

pub struct Looped {
    rate: f32,
    voice: &'static Voice,
    revs: Revs,
    rpm: Glide,
    load: Glide,
    /// The engine's own beat, which the intake growls to.
    beat: LowPass,
    wander: LowPass,
    noise: [Noise; 2],
    growl: [Svf; 2],
    moan: [Svf; 2],
}

impl Looped {
    pub fn new(rate: f32, revs: Revs, kind: Kind) -> Self {
        Self {
            rate,
            voice: match kind {
                Kind::Six => &SIX,
                Kind::V8 => &V8,
            },
            revs,
            rpm: Glide::new(rate, 0.03),
            load: Glide::new(rate, 0.06),
            beat: LowPass::new(rate),
            wander: LowPass::new(rate),
            noise: [Noise::new(41), Noise::new(43)],
            growl: [Svf::new(rate), Svf::new(rate)],
            moan: [Svf::new(rate), Svf::new(rate)],
        }
    }

    pub fn next(&mut self, drive: &Drive) -> [f32; 2] {
        let voice = self.voice;
        let rpm = self.rpm.next(drive.rpm.max(0.0));
        let load = self.load.next(drive.throttle.clamp(0.0, 1.0));
        // Turned off, it dies away below the slowest it can run.
        let runs = ((rpm - 120.0) / 380.0).clamp(0.0, 1.0);
        if runs == 0.0 {
            return [0.0; 2];
        }
        let hiss = self.noise.each_mut().map(Noise::next);
        // It never turns quite evenly, least of all when it idles.
        let uneven = self.wander.next(hiss[0], 3.0)
            * voice.uneven
            * (voice.idle / rpm.max(voice.idle)).powi(2);
        let weak = 1.0 - 0.45 * drive.weak * f32::from(u8::from(hiss[1] * uneven > 0.0));
        // A little gas already sounds like pulling.
        let heard = load.powf(0.6);
        let (pull, lift) = loud(&voice.loud, rpm);
        let level = decibels(lift + (pull - lift) * heard) * runs * weak;
        let pipes = self
            .revs
            .next(rpm * (1.0 + 0.02 * uneven), heard, self.rate);
        // Each ear hears both pipes, its own one better.
        let both = (pipes[0] + pipes[1]) * 0.60;
        let apart = (pipes[0] - pipes[1]) * voice.apart;
        let out = [both + apart, both - apart];
        // The bonnet is open: air rushes into the carburettor with each beat.
        let beat = self.beat.next((out[0] + out[1]).abs(), 160.0);
        let revs = (rpm / voice.redline).min(1.1);
        let air = load * (0.25 + 0.75 * revs);
        [0, 1].map(|i| {
            let rush = hiss[i] * (0.15 + 5.0 * beat);
            let growl = self.growl[i]
                .next(rush, voice.growl.0 + voice.growl.1 * revs, 1.2)
                .band;
            let moan = self.moan[i].next(rush, 1150.0 + 900.0 * revs, 0.9).band;
            (out[i] + (growl * 0.50 + moan * 0.12) * air) * level
        })
    }
}

fn decibels(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}

fn loud(at: &[(f32, f32, f32)], rpm: f32) -> (f32, f32) {
    let rpm = rpm.clamp(at[0].0, at[at.len() - 1].0);
    let i = at.partition_point(|at| at.0 < rpm).max(1);
    let (a, b) = (at[i - 1], at[i.min(at.len() - 1)]);
    let t = (rpm - a.0) / (b.0 - a.0).max(1.0);
    (a.1 + (b.1 - a.1) * t, a.2 + (b.2 - a.2) * t)
}
