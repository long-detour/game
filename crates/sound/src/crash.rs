//! Crashes: sheet metal that crumples, a scrape along a rail, glass. It lasts as long as the metal
//! takes energy, so a long slow crash sounds long, and the game never has to say "a big one".

use crate::{
    dsp::{Glide, LowPass, Noise, Svf},
    splash::Splash,
};
use std::f32::consts::TAU;

/// What was smashed since the last frame, by you and by everybody you can hear.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Smash {
    /// Kilojoules that went into metal: 100 is 50 km/h into a tree.
    pub metal: f32,
    /// 0..1: how fast metal slides along something, now.
    pub scrape: f32,
    /// Lamps and windows that broke.
    pub glass: f32,
    /// 0..1: how hard a car hit a traffic cone, which is hollow.
    pub plastic: f32,
    /// 0..1: how fast a car went into a bush.
    pub leaves: f32,
    /// 0..1: how hard a car went into the lake; a little for each gulp of air that comes up.
    pub water: f32,
    /// Where most of it is: -1 left, 1 right.
    pub right: f32,
}

/// What a car's panels ring at when they're struck, Hz, and how long, as a filter's sharpness.
/// None is a multiple of another, or it would sound like a bell.
const PANELS: [(f32, f32); 6] = [
    (173.0, 9.0),
    (291.0, 12.0),
    (467.0, 14.0),
    (811.0, 16.0),
    (1390.0, 18.0),
    (2530.0, 22.0),
];
/// Kilojoules at once that are as loud as it gets.
const LOUDEST: f32 = 30.0;
/// Below this nothing is heard.
const QUIET: f32 = 1e-4;

pub struct Crash {
    rate: f32,
    noise: Noise,
    /// How hard metal is crumpling just now, and how much is still settling, 0 to 1.
    crumple: f32,
    settle: f32,
    panels: [Svf; PANELS.len()],
    buckle: LowPass,
    boom: Boom,
    scrape: Scrape,
    glass: Glass,
    plastic: Plastic,
    leaves: Leaves,
    water: Splash,
    right: f32,
    side: Glide,
}

impl Crash {
    pub fn new(rate: f32) -> Self {
        Self {
            rate,
            noise: Noise::new(601),
            crumple: 0.0,
            settle: 0.0,
            panels: std::array::from_fn(|_| Svf::new(rate)),
            buckle: LowPass::new(rate),
            boom: Boom::default(),
            scrape: Scrape::new(rate),
            glass: Glass::new(rate),
            plastic: Plastic::new(rate),
            leaves: Leaves::new(rate),
            water: Splash::new(rate),
            right: 0.0,
            side: Glide::new(rate, 0.05),
        }
    }

    pub fn smash(&mut self, now: Smash) {
        let hit = (now.metal / LOUDEST).clamp(0.0, 1.0).sqrt();
        if hit > self.crumple {
            self.boom.strike(hit);
            self.crumple = hit;
        }
        self.settle = self.settle.max(hit * 0.5);
        self.scrape.wanted = now.scrape.clamp(0.0, 1.0);
        self.glass.shatter(now.glass);
        self.plastic.strike(now.plastic);
        self.leaves.left = self.leaves.left.max(now.leaves.clamp(0.0, 1.0));
        self.water.strike(now.water);
        if now != Smash::default() {
            self.right = now.right.clamp(-1.0, 1.0);
        }
    }

    pub fn next(&mut self) -> [f32; 2] {
        let sum = self.metal()
            + self.scrape.next(&mut self.noise)
            + self.glass.next()
            + self.plastic.next(&mut self.noise)
            + self.leaves.next(&mut self.noise)
            + self.water.next(&mut self.noise);
        if sum == 0.0 {
            return [0.0; 2];
        }
        let right = self.side.next(self.right) * 0.6;
        [sum * (1.0 - right.max(0.0)), sum * (1.0 + right.min(0.0))]
    }

    /// Metal gives in many small cracks, not all at once: each strikes the panels, which ring.
    fn metal(&mut self) -> f32 {
        if self.settle < QUIET {
            return 0.0;
        }
        self.crumple *= 1.0 - 1.0 / (0.09 * self.rate);
        self.settle *= 1.0 - 1.0 / (0.35 * self.rate);
        let cracks = 25.0 + 900.0 * self.crumple;
        let mut struck = 0.0;
        if self.noise.next().abs() * self.rate < cracks {
            let size = self.noise.next();
            struck = size * size.abs() * (self.crumple + 0.25 * self.settle) * 60.0;
        }
        let ring: f32 = self
            .panels
            .iter_mut()
            .zip(PANELS)
            .map(|(panel, (hz, q))| panel.next(struck, hz, q).band)
            .sum();
        // Under the cracks, the sheet tears: rough and dull.
        let tear = self.buckle.next(self.noise.next(), 900.0) * self.crumple * self.crumple;
        ring * 0.55 + tear * 1.1 + self.boom.next(self.rate)
    }
}

/// The blow itself, felt more than heard.
#[derive(Default)]
struct Boom {
    size: f32,
    age: f32,
}

impl Boom {
    fn strike(&mut self, size: f32) {
        // A crash is one blow, however many frames it lasts.
        if self.size * (-self.age / 0.12).exp() < size * 0.6 {
            (self.size, self.age) = (size, 0.0);
        }
    }

    fn next(&mut self, rate: f32) -> f32 {
        let t = self.age;
        self.age += 1.0 / rate;
        let turns = 42.0 * t + 48.0 * 0.04 * (1.0 - (-t / 0.04).exp());
        (turns * TAU).sin() * (t / 0.003).min(1.0) * (-t / 0.12).exp() * self.size * 0.8
    }
}

/// Metal along metal: a hoarse screech that never holds one note.
struct Scrape {
    wanted: f32,
    loud: Glide,
    drift: LowPass,
    bands: [Svf; 2],
}

impl Scrape {
    fn new(rate: f32) -> Self {
        Self {
            wanted: 0.0,
            loud: Glide::new(rate, 0.03),
            drift: LowPass::new(rate),
            bands: [Svf::new(rate), Svf::new(rate)],
        }
    }

    fn next(&mut self, noise: &mut Noise) -> f32 {
        let loud = self.loud.next(self.wanted);
        if loud < QUIET {
            return 0.0;
        }
        let drift = self.drift.next(noise.next(), 14.0) * 40.0;
        let hoarse = noise.next();
        let low = self.bands[0].next(hoarse, 1150.0 * (1.0 + 0.2 * drift), 5.0);
        let high = self.bands[1].next(hoarse, 3100.0 * (1.0 + 0.12 * drift), 8.0);
        (low.band + 0.7 * high.band) * loud * (0.6 + 0.4 * drift).clamp(0.1, 1.2) * 1.1
    }
}

/// A hollow thump: soft walls round air, which ring low and not for long.
struct Plastic {
    rate: f32,
    size: f32,
    age: f32,
    soft: LowPass,
    walls: [Svf; 3],
}

impl Plastic {
    /// Hz, how sharp, how loud.
    const RINGS: [(f32, f32, f32); 3] = [(196.0, 6.0, 1.0), (437.0, 7.0, 0.6), (905.0, 5.0, 0.3)];

    fn new(rate: f32) -> Self {
        Self {
            rate,
            size: 0.0,
            age: 0.0,
            soft: LowPass::new(rate),
            walls: std::array::from_fn(|_| Svf::new(rate)),
        }
    }

    fn strike(&mut self, size: f32) {
        // A car that pushes one along hits it every frame.
        if size > 0.02 && (self.size == 0.0 || self.age > 0.06) {
            (self.size, self.age) = (size.min(1.0), 0.0);
        }
    }

    fn next(&mut self, noise: &mut Noise) -> f32 {
        if self.size == 0.0 {
            return 0.0;
        }
        self.age += 1.0 / self.rate;
        if self.age > 0.4 {
            self.size = 0.0;
        }
        let struck = self.soft.next(noise.next(), 500.0) * (-self.age / 0.012).exp() * self.size;
        let rings = self.walls.iter_mut().zip(Self::RINGS);
        rings
            .map(|(wall, (hz, q, loud))| wall.next(struck, hz, q).band * loud)
            .sum::<f32>()
            * 40.0
    }
}

/// Leaves and twigs along the metal: a rush of many small snaps, high and dry.
struct Leaves {
    rate: f32,
    /// How much of the rush is still to come, 0 to 1.
    left: f32,
    gust: LowPass,
    dry: Svf,
}

impl Leaves {
    fn new(rate: f32) -> Self {
        Self {
            rate,
            left: 0.0,
            gust: LowPass::new(rate),
            dry: Svf::new(rate),
        }
    }

    fn next(&mut self, noise: &mut Noise) -> f32 {
        if self.left < QUIET {
            return 0.0;
        }
        self.left *= 1.0 - 1.0 / (0.16 * self.rate);
        let uneven = (0.6 + 9.0 * self.gust.next(noise.next(), 28.0)).clamp(0.1, 1.6);
        let snap = if noise.next().abs() < 0.012 { 3.6 } else { 0.0 };
        let rush = noise.next() * (0.35 + snap);
        self.dry.next(rush, 2600.0, 0.8).band * uneven * self.left
    }
}

/// Bits of glass that fall on the road: each rings high, and only for a moment.
struct Glass {
    rate: f32,
    noise: Noise,
    bits: [Bit; 14],
}

#[derive(Clone, Copy, Default)]
struct Bit {
    hz: f32,
    size: f32,
    /// Seconds since it landed; negative while it falls.
    age: f32,
    rings: f32,
}

impl Glass {
    fn new(rate: f32) -> Self {
        Self {
            rate,
            noise: Noise::new(701),
            bits: [Bit::default(); 14],
        }
    }

    fn shatter(&mut self, lamps: f32) {
        if lamps <= 0.0 {
            return;
        }
        let mut any = || self.noise.next() * 0.5 + 0.5;
        for (i, bit) in self.bits.iter_mut().enumerate() {
            // The first few break, the others land afterwards.
            let falls = if i < 5 { 0.012 } else { 0.55 };
            *bit = Bit {
                hz: 2600.0 + 5200.0 * any(),
                size: (0.05 + 0.09 * any()) * lamps.min(2.0).sqrt(),
                age: -falls * any(),
                rings: 0.012 + 0.05 * any(),
            };
        }
    }

    fn next(&mut self) -> f32 {
        let mut sum = 0.0;
        for bit in &mut self.bits {
            if bit.size == 0.0 {
                continue;
            }
            bit.age += 1.0 / self.rate;
            if bit.age > bit.rings * 8.0 {
                bit.size = 0.0;
            } else if bit.age > 0.0 {
                sum += (bit.age * bit.hz * TAU).sin() * (-bit.age / bit.rings).exp() * bit.size;
            }
        }
        sum
    }
}
