//! The band: plucked strings, an electric piano, saws, a bass and a drum kit, and a room.

use crate::dsp::{Noise, Svf};
use std::f32::consts::TAU;

/// The pitch of a MIDI note: 69 is the A at 440 Hz.
pub fn hz(note: i32) -> f32 {
    440.0 * 2f32.powf((note - 69) as f32 / 12.0)
}

/// Notes that sound at once; the oldest makes room for a new one.
pub struct Poly<V> {
    voices: Vec<V>,
    next: usize,
}

impl<V> Poly<V> {
    pub fn new(count: usize, voice: impl FnMut(usize) -> V) -> Self {
        Self {
            voices: (0..count).map(voice).collect(),
            next: 0,
        }
    }

    pub fn free(&mut self) -> &mut V {
        self.next = (self.next + 1) % self.voices.len();
        &mut self.voices[self.next]
    }

    pub fn sum(&mut self, next: impl FnMut(&mut V) -> f32) -> f32 {
        self.voices.iter_mut().map(next).sum()
    }
}

/// A plucked string: a burst of noise going round a loop as long as the note's wave, a little
/// duller each time (Karplus and Strong).
pub struct Pluck {
    rate: f32,
    line: Vec<f32>,
    at: usize,
    delay: f32,
    keep: f32,
    level: f32,
    left: f32,
    noise: Noise,
}

impl Pluck {
    pub fn new(rate: f32, seed: usize) -> Self {
        Self {
            rate,
            // The lowest string is 65 Hz.
            line: vec![0.0; (rate / 60.0) as usize],
            at: 0,
            delay: 100.0,
            keep: 0.0,
            level: 0.0,
            left: 0.0,
            noise: Noise::new(seed as u32 + 11),
        }
    }

    /// `soft` 0..1: a nail or the flesh of the thumb.
    pub fn play(&mut self, note: i32, level: f32, soft: f32, seconds: f32) {
        let hz = hz(note);
        self.delay = (self.rate / hz - 0.5).min(self.line.len() as f32 - 2.0);
        self.keep = 0.001f32.powf(1.0 / (hz * seconds));
        (self.level, self.left) = (level, seconds);
        let length = self.delay as usize + 2;
        let size = self.line.len();
        // Plucked a fifth of the way along the string: that harmonic is missing.
        let pick = length / 5;
        let k = 1.0 - 0.8 * soft;
        let mut smooth = 0.0;
        for i in 0..length {
            smooth += (self.noise.next() - smooth) * k;
            self.line[(self.at + size - length + i) % size] = smooth;
        }
        for i in (pick..length).rev() {
            let before = self.line[(self.at + size - length + i - pick) % size];
            self.line[(self.at + size - length + i) % size] -= 0.7 * before;
        }
    }

    pub fn next(&mut self) -> f32 {
        if self.left <= 0.0 {
            return 0.0;
        }
        self.left -= 1.0 / self.rate;
        let size = self.line.len();
        let back = self.delay as usize;
        let part = self.delay - back as f32;
        let read = |n: usize| self.line[(self.at + size - n) % size];
        let (a, b, c) = (read(back), read(back + 1), read((back + 2).min(size)));
        let now = a + (b - a) * part;
        let before = b + (c - b) * part;
        let y = (now + before) * 0.5 * self.keep;
        self.line[self.at] = y;
        self.at = (self.at + 1) % size;
        y * self.level * (self.left * 20.0).min(1.0)
    }
}

/// An electric piano: a sine that bends another, and the short ring of the tine.
pub struct Key {
    rate: f32,
    step: f32,
    phase: f32,
    age: f32,
    level: f32,
    held: f32,
}

impl Key {
    pub fn new(rate: f32) -> Self {
        Self {
            rate,
            step: 0.0,
            phase: 0.0,
            age: 99.0,
            level: 0.0,
            held: 0.0,
        }
    }

    pub fn play(&mut self, note: i32, level: f32, held: f32) {
        self.step = hz(note) / self.rate;
        (self.phase, self.age, self.level, self.held) = (0.0, 0.0, level, held);
    }

    pub fn next(&mut self) -> f32 {
        if self.age > self.held + 0.5 {
            return 0.0;
        }
        let t = self.age;
        self.age += 1.0 / self.rate;
        self.phase = (self.phase + self.step).fract();
        let a = self.phase * TAU;
        let bend = 1.6 * self.level.sqrt() * (-t * 5.0).exp() + 0.25;
        let tine = (a * 7.0).sin() * (-t * 22.0).exp() * 0.12;
        let fall = (-t * 1.3).exp() * (-(t - self.held).max(0.0) * 14.0).exp();
        ((a + bend * a.sin()).sin() + tine) * fall * self.level * (t * 400.0).min(1.0)
    }
}

/// A saw without the harshness its corner would have (polyBLEP).
#[derive(Default)]
struct Saw(f32);

impl Saw {
    fn next(&mut self, step: f32) -> f32 {
        self.0 = (self.0 + step).fract();
        let p = self.0;
        let corner = if p < step {
            let t = p / step;
            2.0 * t - t * t - 1.0
        } else if p > 1.0 - step {
            let t = (p - 1.0) / step;
            t * t + 2.0 * t + 1.0
        } else {
            0.0
        };
        2.0 * p - 1.0 - corner
    }
}

/// How a synthesizer's note goes: seconds to come, to stay and to go, and what its filter does.
#[derive(Clone, Copy)]
pub struct Patch {
    pub attack: f32,
    pub release: f32,
    /// The filter opens to `bright` and closes to `dull`, Hz, in `close` seconds.
    pub bright: f32,
    pub dull: f32,
    pub close: f32,
    pub q: f32,
    /// How far apart its two saws are tuned.
    pub wide: f32,
}

pub struct Lead {
    rate: f32,
    saws: [Saw; 2],
    filter: Svf,
    patch: Patch,
    step: f32,
    age: f32,
    held: f32,
    level: f32,
    now: f32,
}

impl Lead {
    pub fn new(rate: f32, patch: Patch) -> Self {
        Self {
            rate,
            saws: [Saw(0.0), Saw(0.37)],
            filter: Svf::new(rate),
            patch,
            step: 0.001,
            age: 99.0,
            held: 0.0,
            level: 0.0,
            now: 0.0,
        }
    }

    pub fn play(&mut self, note: i32, level: f32, held: f32) {
        self.step = hz(note) / self.rate;
        (self.age, self.held, self.level) = (0.0, held, level);
    }

    pub fn next(&mut self) -> f32 {
        let p = self.patch;
        if self.age > self.held + p.release * 7.0 {
            return 0.0;
        }
        let t = self.age;
        self.age += 1.0 / self.rate;
        // From wherever the last note left it, so that taking its place doesn't click.
        let (to, seconds) = if t < self.held {
            (self.level, p.attack)
        } else {
            (0.0, p.release)
        };
        self.now += (to - self.now) / (seconds * self.rate).max(1.0);
        let sum = self.saws[0].next(self.step * (1.0 + p.wide))
            + self.saws[1].next(self.step * (1.0 - p.wide));
        let open = p.dull + (p.bright - p.dull) * (-t / p.close).exp();
        self.filter.next(sum * 0.5, open, p.q).low * self.now
    }
}

/// Kick, snare, hat, and a brush over the snare's skin.
pub struct Drums {
    rate: f32,
    ages: [f32; 4],
    levels: [f32; 4],
    noise: Noise,
    snare: Svf,
    hat: Svf,
    brush: Svf,
}

#[derive(Clone, Copy)]
pub enum Drum {
    Kick,
    Snare,
    Hat,
    Brush,
}

impl Drums {
    pub fn new(rate: f32) -> Self {
        Self {
            rate,
            ages: [9.0; 4],
            levels: [0.0; 4],
            noise: Noise::new(5),
            snare: Svf::new(rate),
            hat: Svf::new(rate),
            brush: Svf::new(rate),
        }
    }

    pub fn hit(&mut self, drum: Drum, level: f32) {
        self.ages[drum as usize] = 0.0;
        self.levels[drum as usize] = level;
    }

    /// Seconds since the kick, for what makes room for it.
    pub fn since_kick(&self) -> f32 {
        self.ages[0]
    }

    pub fn next(&mut self) -> f32 {
        let [kick, snare, hat, brush] = self.ages;
        for age in &mut self.ages {
            *age += 1.0 / self.rate;
        }
        let noise = self.noise.next();
        let soft = |t: f32| (t * 700.0).min(1.0);
        let turns = 48.0 * kick + 90.0 * 0.028 * (1.0 - (-kick / 0.028).exp());
        let mut out = (turns * TAU).sin() * (-kick * 9.0).exp() * soft(kick) * self.levels[0];
        let skin = (snare * 185.0 * TAU).sin() * (-snare * 26.0).exp() * 0.5;
        let wires = self.snare.next(noise, 2300.0, 0.7).band * (-snare * 15.0).exp();
        out += (skin + wires) * soft(snare) * self.levels[1];
        let tick = self.hat.next(noise, 7800.0, 1.0).band * (-hat * 42.0).exp();
        out += tick * soft(hat) * self.levels[2];
        // A brush is drawn, not struck: it swells first.
        let sweep = (brush * 22.0).min(1.0) * (-brush * 11.0).exp();
        out += self.brush.next(noise, 3300.0, 0.6).band * sweep * self.levels[3];
        out
    }
}

/// A room: four echoes that feed each other (a feedback delay network).
pub struct Room {
    lines: [Vec<f32>; 4],
    at: [usize; 4],
    dull: [f32; 4],
    keep: f32,
}

impl Room {
    pub fn new(rate: f32) -> Self {
        Self {
            lines: [0.0297, 0.0371, 0.0411, 0.0437].map(|s| vec![0.0; (s * rate) as usize]),
            at: [0; 4],
            dull: [0.0; 4],
            keep: 0.80,
        }
    }

    pub fn next(&mut self, x: f32) -> [f32; 2] {
        for i in 0..4 {
            let echo = self.lines[i][self.at[i]];
            self.dull[i] += (echo - self.dull[i]) * 0.45;
        }
        let out = self.dull;
        let half = out.iter().sum::<f32>() * 0.5;
        for i in 0..4 {
            self.lines[i][self.at[i]] = x + (out[i] - half) * self.keep;
            self.at[i] = (self.at[i] + 1) % self.lines[i].len();
        }
        [out[0] + out[2], out[1] + out[3]].map(|s| s * 0.5)
    }
}
