//! How metal gives way.

use crate::look::{POINTS, grid_point};
use bevy::prelude::*;
use car::Knock;

/// No part moves farther than this from where it was, metres.
const DEEPEST: f32 = 0.6;

#[derive(Clone, Copy)]
pub struct Dent {
    at: Vec3,
    push: Vec3,
    depth: f32,
    radius: f32,
}

impl Dent {
    pub fn new(knock: &Knock) -> Self {
        let depth = ((knock.speed - 1.0) * 0.04).clamp(0.02, 0.55);
        Self {
            at: knock.at,
            push: knock.push,
            depth,
            radius: 0.55 + depth * 1.8,
        }
    }

    fn moves(&self, p: Vec3) -> Vec3 {
        let from = p - self.at;
        let deep = from.dot(self.push);
        let across = from - self.push * deep;
        let k = (across.length_squared() + 0.4 * deep * deep) / (self.radius * self.radius);
        self.push * self.depth * (1.0 - k).max(0.0).powi(2)
    }
}

/// How far each point of the car's grid has moved.
pub fn moved(dents: &[Dent]) -> [Vec3; POINTS] {
    std::array::from_fn(|i| {
        let all = dents.iter().map(|dent| dent.moves(grid_point(i)));
        all.sum::<Vec3>().clamp_length_max(DEEPEST)
    })
}
