//! Your steps, once you're out of the car.

use crate::{
    Around,
    dsp::{Noise, Svf},
};
use std::f32::consts::TAU;

/// Asphalt, gravel, grass, water, a tiled floor, planks over water: how high it sounds, how long it lasts in seconds, how grainy it
/// is, how much the ground thuds, and how loud it is.
const GROUNDS: [[f32; 5]; 6] = [
    [1500.0, 0.022, 0.0, 0.50, 0.9],
    [2300.0, 0.060, 0.9, 0.30, 1.0],
    [800.0, 0.080, 0.3, 0.25, 0.7],
    [560.0, 0.140, 0.6, 0.10, 1.3],
    [1900.0, 0.013, 0.0, 0.75, 0.9],
    [420.0, 0.045, 0.0, 1.10, 0.9],
];

pub struct Feet {
    rate: f32,
    age: f32,
    hard: f32,
    ground: [f32; 5],
    noise: Noise,
    grains: Noise,
    grain: f32,
    sole: Svf,
}

impl Feet {
    pub fn new(rate: f32) -> Self {
        Self {
            rate,
            age: 1.0,
            hard: 0.0,
            ground: GROUNDS[0],
            noise: Noise::new(811),
            grains: Noise::new(821),
            grain: 0.0,
            sole: Svf::new(rate),
        }
    }

    pub fn set(&mut self, now: &Around) {
        if now.step > 0.0 {
            (self.age, self.hard) = (0.0, now.step.min(1.0));
            self.ground = GROUNDS[(now.soft.max(0.0) as usize).min(GROUNDS.len() - 1)];
        }
    }

    pub fn next(&mut self) -> f32 {
        let [hz, lasts, grainy, thuds, loud] = self.ground;
        let t = self.age;
        if t > lasts * 7.0 {
            return 0.0;
        }
        self.age += 1.0 / self.rate;
        // Heel, then toe.
        let press = |t: f32| {
            if t < 0.0 {
                0.0
            } else {
                (t / 0.003).min(1.0) * (-t / lasts).exp()
            }
        };
        let press = press(t) + 0.6 * press(t - 0.07);
        // Stones that move, one by one.
        self.grain *= 0.992;
        if self.grains.next() > 0.985 {
            self.grain = 1.0;
        }
        let rough = 1.0 - grainy + grainy * 1.6 * self.grain;
        let scuff = self.sole.next(self.noise.next() * rough, hz, 0.8).band;
        let thud = (t * 85.0 * TAU).sin() * (-t / 0.03).exp() * thuds;
        (scuff * press * 0.5 + thud * 0.35) * loud * self.hard
    }
}
