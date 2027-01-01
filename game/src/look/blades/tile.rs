//! The mesh of a tile of grass: blades, and stalks with seed heads.

use crate::look::plants::unit;
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use std::f32::consts::TAU;

/// From `from` metres on, a tile has only a `share` of its blades, which has to be at least what
/// `standing` in blades.wesl leaves there. `rows` and `stalk`: how high up a blade or a stalk its
/// corners are, without the tip.
pub struct Level {
    pub from: f32,
    pub share: f32,
    rows: &'static [f32],
    stalk: &'static [f32],
}

const fn level(from: f32, share: f32, rows: &'static [f32], stalk: &'static [f32]) -> Level {
    Level {
        from,
        share,
        rows,
        stalk,
    }
}

pub const LEVELS: [Level; 6] = [
    level(0.0, 1.0, &[0.0, 0.38, 0.72], &[0.0, 0.4, 0.74]),
    level(5.0, 0.77, &[0.0, 0.55], &[0.0, 0.4, 0.74]),
    level(8.0, 0.44, &[0.0, 0.55], &[0.0, 0.74, 0.84]),
    level(11.5, 0.29, &[0.0, 0.55], &[0.0, 0.74, 0.84]),
    level(15.0, 0.21, &[0.0], &[0.0, 0.74, 0.84]),
    level(21.0, 0.14, &[0.0], &[0.0, 0.74, 0.84]),
];
/// One blade in so many is a stalk with a seed head, where they grow thickest.
const STALKS: u32 = 10;
/// Near us a seed head is so many small ears on its stalk, left and right in turn.
const EARS: [u32; LEVELS.len()] = [9, 5, 0, 0, 0, 0];
const TUFTS: f32 = 22.0;

/// What the corners of a tile hold, for blades.wesl.
#[derive(Default)]
struct Sward {
    /// Where the tuft is, across and along the tile, and between them the blade's place in the order
    /// in which they go.
    positions: Vec<[f32; 3]>,
    /// Across the blade, -1 to 1 and for an ear further, and up it.
    uvs: Vec<[f32; 2]>,
    /// Numbers of its own.
    own: Vec<[f32; 2]>,
    /// From the tuft to the blade's foot; 1 for a stalk; the tuft's own number.
    colours: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

/// What all corners of a blade have in common.
struct Blade {
    position: [f32; 3],
    own: [f32; 2],
    colour: [f32; 4],
}

impl Blade {
    fn new(i: u32, blades: u32, stalk: bool) -> Self {
        let r = |k: u32| unit(i, 70 + k);
        let loose = r(0) < 0.3;
        let tuft = if loose {
            1000 + i
        } else {
            (r(1) * TUFTS) as u32
        };
        let (sin, cos) = (r(2) * TAU).sin_cos();
        let out = if loose {
            0.01
        } else {
            0.16 * r(3).powf(0.7) * (0.6 + 0.8 * unit(tuft, 63))
        };
        let stalk = f32::from(u8::from(stalk));
        Self {
            position: [unit(tuft, 61), i as f32 / blades as f32, unit(tuft, 62)],
            own: [r(4), r(5)],
            colour: [cos * out, sin * out, stalk, unit(tuft, 64)],
        }
    }
}

impl Sward {
    fn corner(&mut self, blade: &Blade, side: f32, up: f32) -> u32 {
        self.positions.push(blade.position);
        self.uvs.push([side, up]);
        self.own.push(blade.own);
        self.colours.push(blade.colour);
        self.positions.len() as u32 - 1
    }

    fn blade(&mut self, blade: &Blade, rows: &[f32]) {
        let mut below = None;
        for &up in rows {
            let pair = [-1.0, 1.0].map(|side| self.corner(blade, side, up));
            if let Some([a, b]) = below.replace(pair) {
                let [c, d] = pair;
                self.indices.extend([a, b, c, c, b, d]);
            }
        }
        let tip = self.corner(blade, 0.0, 1.0);
        self.indices
            .extend(below.into_iter().flatten().chain([tip]));
    }

    /// The ears at the upper end of a stalk, left and right in turn, shorter towards the tip.
    fn ears(&mut self, blade: &Blade, many: u32) {
        for n in 0..many {
            let along = n as f32 / many as f32;
            let up = 0.75 + 0.20 * along;
            let side = (1.0 - 0.5 * along) * if n % 2 == 0 { 1.9 } else { -1.9 };
            let ear = [(0.0, up), (side, up + 0.055), (side * 0.3, up + 0.085)];
            for (side, up) in ear {
                let corner = self.corner(blade, side, up.min(1.0));
                self.indices.push(corner);
            }
        }
    }
}

/// The blades of a tile for one of `LEVELS`.
pub fn tile(blades: u32, level: usize) -> Mesh {
    let Level {
        share, rows, stalk, ..
    } = LEVELS[level];
    let mut all = Sward::default();
    for i in 0..(blades as f32 * share) as u32 {
        let heads = i % STALKS == 5;
        let blade = Blade::new(i, blades, heads);
        all.blade(&blade, if heads { stalk } else { rows });
        if heads {
            all.ears(&blade, EARS[level]);
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, all.positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, all.uvs)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, all.own)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, all.colours)
    .with_inserted_indices(Indices::U32(all.indices))
}
