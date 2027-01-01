//! What rises with speed: the tyres on the road, and the wind.

use crate::{
    Drive, Ground,
    dsp::{Glide, LowPass, Noise, Svf},
};
use std::f32::consts::TAU;

/// Left and right hear their own noise, so it sits around you and not in the middle.
struct Side {
    noise: Noise,
    hum: Svf,
    roar: Svf,
    crunch: Svf,
    soft: LowPass,
    /// Takes the hiss off the asphalt: it would lie over the engine.
    dull: LowPass,
}

pub struct Tyres {
    sides: [Side; 2],
    speed: Glide,
    contact: Glide,
    /// How much of each: asphalt, gravel, grass.
    on: [Glide; 3],
    stones: Noise,
    stone: f32,
    squeals: [Squeal; 2],
}

/// Rubber that sticks and lets go, some 800 times a second.
struct Squeal {
    rate: f32,
    phase: f32,
    pitch: f32,
    amount: Glide,
    wander: LowPass,
    noise: Noise,
    scrub: Svf,
}

impl Squeal {
    fn new(rate: f32, pitch: f32, seed: u32) -> Self {
        Self {
            rate,
            phase: 0.0,
            pitch,
            amount: Glide::new(rate, 0.05),
            wander: LowPass::new(rate),
            noise: Noise::new(seed),
            scrub: Svf::new(rate),
        }
    }

    fn next(&mut self, slip: f32, speed: f32) -> f32 {
        // A tyre that only works hard says nothing yet; and nothing squeals at walking pace.
        let heard = ((slip - 0.18) / 0.6).clamp(0.0, 1.0) * ((speed - 3.0) / 8.0).clamp(0.0, 1.0);
        let amount = self.amount.next(heard);
        let hiss = self.noise.next();
        // Never quite one note: that is what makes it rubber and not a whistle.
        let wander = self.wander.next(hiss, 14.0) * 22.0;
        if amount < 0.0005 {
            return 0.0;
        }
        let hz = self.pitch * (1.0 - 0.16 * amount) * (1.0 + 0.11 * wander);
        self.phase += hz / self.rate;
        self.phase -= self.phase.floor();
        let t = self.phase * TAU;
        let tone = t.sin() + 0.45 * (2.0 * t).sin() + 0.18 * (3.0 * t).sin();
        let scrub = self.scrub.next(hiss, 900.0 + 500.0 * amount, 0.9).band;
        amount * (tone * 0.085 * amount * (0.7 + 0.5 * wander.abs()).min(1.3) + scrub * 0.40)
    }
}

impl Tyres {
    pub fn new(rate: f32) -> Self {
        let side = |seed| Side {
            noise: Noise::new(seed),
            hum: Svf::new(rate),
            roar: Svf::new(rate),
            crunch: Svf::new(rate),
            soft: LowPass::new(rate),
            dull: LowPass::new(rate),
        };
        Self {
            sides: [side(11), side(23)],
            speed: Glide::new(rate, 0.06),
            contact: Glide::new(rate, 0.02),
            on: [0; 3].map(|_| Glide::new(rate, 0.05)),
            stones: Noise::new(31),
            stone: 0.0,
            squeals: [Squeal::new(rate, 860.0, 41), Squeal::new(rate, 730.0, 43)],
        }
    }

    pub fn next(&mut self, drive: &Drive) -> [f32; 2] {
        let speed = self.speed.next(drive.speed.max(0.0));
        let contact = self.contact.next(drive.contact.clamp(0.0, 1.0));
        let is = |ground| f32::from(u8::from(drive.ground == ground));
        let asphalt = self.on[0].next(is(Ground::Asphalt));
        let gravel = self.on[1].next(is(Ground::Gravel));
        let grass = self.on[2].next(is(Ground::Grass));
        // 1 at 100 km/h.
        let v = speed / 27.8;
        let loud = v.powf(1.4).min(2.2);

        // Stones thrown at the floor, more of them the faster it goes.
        self.stone *= 0.985;
        if self.stones.next() > 1.0 - (0.0012 + 0.006 * v) * v.min(1.0) {
            self.stone = 0.4 + 0.6 * self.stones.next().abs();
        }

        let squeal = (self.squeals[0].next(drive.slip_front, speed)
            + self.squeals[1].next(drive.slip_rear, speed))
            * (asphalt + 0.0 * gravel)
            * contact;

        self.sides.each_mut().map(|side| {
            let white = side.noise.next();
            let hum = side.hum.next(white, 95.0 + 60.0 * v, 1.0).band;
            let roar = side.roar.next(white, 520.0 + 330.0 * v, 0.8).band;
            let crunch = side
                .crunch
                .next(white * (0.35 + 2.2 * self.stone), 2100.0, 0.7);
            let soft = side.soft.next(white, 380.0);
            let smooth = side.dull.next(hum * 0.50 + roar * 0.24, 1100.0) * 0.85;
            let rolling = asphalt * smooth
                + gravel * (hum * 0.9 + crunch.band * 0.62 + crunch.low * 0.10)
                + grass * (hum * 0.75 + soft * 0.52);
            rolling * loud * contact + squeal
        })
    }
}

struct Ear {
    noise: Noise,
    rush: Svf,
    hiss: Svf,
    dull: LowPass,
}

pub struct Wind {
    ears: [Ear; 2],
    speed: Glide,
    gust: LowPass,
    gust_noise: Noise,
}

impl Wind {
    pub fn new(rate: f32) -> Self {
        let ear = |seed| Ear {
            noise: Noise::new(seed),
            rush: Svf::new(rate),
            hiss: Svf::new(rate),
            dull: LowPass::new(rate),
        };
        Self {
            ears: [ear(51), ear(67)],
            speed: Glide::new(rate, 0.12),
            gust: LowPass::new(rate),
            gust_noise: Noise::new(71),
        }
    }

    pub fn next(&mut self, drive: &Drive) -> [f32; 2] {
        let v = self.speed.next(drive.speed.max(0.0)) / 27.8;
        // Slow swells, about one a second.
        let gust = 1.0 + (self.gust.next(self.gust_noise.next(), 0.8) * 55.0).clamp(-0.35, 0.35);
        // Wind grows faster than anything else: hardly there in town, most of what you hear flat out.
        let loud = (v * v).min(3.0) * gust;
        self.ears.each_mut().map(|ear| {
            let white = ear.noise.next();
            let rush = ear.rush.next(white, (240.0 + 260.0 * v) * gust, 0.7).band;
            let hiss = ear.hiss.next(white, 1300.0 + 900.0 * v, 0.6).band;
            // A light breeze when standing still.
            let heard = rush * (0.24 * loud + 0.012 * gust) + hiss * 0.040 * loud * v;
            ear.dull.next(heard, 1500.0)
        })
    }
}
