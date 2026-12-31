//! What the cage is made of: where its points are, and how strong the bars between them.

use crate::{ACROSS, ALONG, LIGHT, POINTS, UP, Wreck};
use glam::Vec3;

/// A bar squeezed to this part of its length is a lump of metal, which gives no more.
const LUMP: f32 = 0.35;
const LUMP_STRENGTH: f32 = 60.0;
/// How far a bar moves before it gives, metres.
const SPRINGS: f32 = 0.008;

#[derive(Clone, Copy, Debug)]
pub struct Bar {
    pub ends: [u8; 2],
    /// 1 for an end that can move, 0 for one that's held.
    pub free: [f32; 2],
    /// Both ends' shares together.
    pub light: f32,
    /// The way from one end to the other in a whole car, metres.
    way: Vec3,
    /// How far the second end has moved from where the first would have it, for good.
    pub bent: Vec3,
    /// Newtons at which it gave when it was whole, and gives now.
    yields: f32,
    pub strength: f32,
    /// Metres for a newton, and the same in the units of one push.
    pub spring: f32,
    pub gives: f32,
    /// How hard it pushes its ends apart in this push.
    pub pushed: Vec3,
}

impl Bar {
    /// It gets stronger as it folds, until it's a lump.
    pub fn harden(&mut self, dt2: f32) {
        let squeezed = -self.bent.dot(self.way) / self.way.length_squared();
        self.strength = self.yields
            * if squeezed > 1.0 - LUMP {
                LUMP_STRENGTH
            } else {
                1.0 + squeezed.max(0.0)
            };
        self.spring = SPRINGS / self.strength;
        self.gives = self.spring / dt2;
    }
}

fn spot(point: usize) -> [usize; 3] {
    [point % ACROSS, point / ACROSS % UP, point / (ACROSS * UP)]
}

pub fn place(point: usize) -> Vec3 {
    let [x, y, z] = spot(point);
    let share = Vec3::new(
        x as f32 / (ACROSS - 1) as f32,
        y as f32 / (UP - 1) as f32,
        z as f32 / (ALONG - 1) as f32,
    );
    Wreck::LOW + (Wreck::HIGH - Wreck::LOW) * share
}

/// The cabin's inside belongs to the rigid car; its doors can be pushed in a little.
pub fn held(point: usize) -> bool {
    let [x, _, z] = spot(point);
    (3..=5).contains(&z) && (1..ACROSS - 1).contains(&x)
}

/// Newtons at which a bar along the car gives, by where it is: weakest at the ends.
fn strength(z: f32) -> f32 {
    const ENDS: [f32; ALONG - 1] = [1.0, 1.45, 2.4, 9.0, 9.0, 4.0, 1.6, 1.0];
    ENDS[(z as usize).min(ALONG - 2)] * 11_000.0
}

pub fn bars() -> Vec<Bar> {
    // Along the car, across it, and upright: how strong beside each other.
    const WAYS: [([usize; 3], f32); 3] = [([0, 0, 1], 1.0), ([1, 0, 0], 1.3), ([0, 1, 0], 0.8)];
    let mut bars = vec![];
    for a in 0..POINTS {
        let from = spot(a);
        for (way, share) in WAYS {
            let to: [usize; 3] = std::array::from_fn(|i| from[i] + way[i]);
            if to[0] >= ACROSS || to[1] >= UP || to[2] >= ALONG {
                continue;
            }
            let b = to[0] + ACROSS * (to[1] + UP * to[2]);
            let free = [a, b].map(|point| if held(point) { 0.0 } else { 1.0 });
            if free == [0.0; 2] {
                continue;
            }
            let yields = strength((from[2] + to[2]) as f32 / 2.0) * share;
            bars.push(Bar {
                ends: [a as u8, b as u8],
                free,
                light: LIGHT * (free[0] + free[1]),
                way: place(b) - place(a),
                bent: Vec3::ZERO,
                yields,
                strength: yields,
                spring: SPRINGS / yields,
                gives: 0.0,
                pushed: Vec3::ZERO,
            });
        }
    }
    bars
}
