//! An old shed.

use super::{
    Stuff::{Steel, Wood},
    rows::{Three, dice},
    shapes::{board, side},
};
use crate::roadside::Parts;
use bevy::prelude::*;

/// Half its length and depth, and how high its front and its back are.
const LONG: f32 = 2.6;
const DEEP: f32 = 1.7;
const FRONT: f32 = 2.75;
const BACK: f32 = 2.05;
/// How far one board is from the next, and one fold of the iron from the next.
const BOARD: f32 = 0.19;
const WAVE: f32 = 0.038;

/// How high the roof is, so far back.
fn roof(z: f32) -> f32 {
    FRONT + (BACK - FRONT) * (z + DEEP) / (2.0 * DEEP)
}

/// An old shed, open at the front: boards with gaps, and a roof of corrugated iron that overhangs.
pub fn shed(parts: &mut Three, foot: Vec3) {
    // It faces the road, more or less.
    let turn = Quat::from_rotation_y(-1.15);
    let at = |x: f32, y: f32, z: f32| foot + turn * Vec3::new(x, y, z);
    let wood = &mut parts[Wood as usize];
    let mut upright = |i: usize, x: f32, z: f32, top: f32, along_x: bool| {
        let out = 0.012 * dice(i, 1);
        let (dx, dz) = if along_x { (0.0, out) } else { (out, 0.0) };
        let low = -0.5 + 0.06 * dice(i, 2);
        let (a, b) = (at(x + dx, low, z + dz), at(x + dx, top, z + dz));
        let half = if along_x {
            Vec3::new(BOARD * 0.48, 0.0, 0.012)
        } else {
            Vec3::new(0.012, 0.0, BOARD * 0.48)
        };
        standing(wood, a, b, turn * half.with_z(0.0), turn * half.with_x(0.0));
    };
    let along = (LONG * 2.0 / BOARD) as usize;
    for i in 0..=along {
        let x = -LONG + i as f32 * BOARD;
        upright(i, x, DEEP, BACK, true);
        // The gate's opening.
        if !(-1.5..0.9).contains(&x) {
            upright(i + 40, x, -DEEP, FRONT, true);
        }
    }
    for i in 0..=(DEEP * 2.0 / BOARD) as usize {
        let z = -DEEP + i as f32 * BOARD;
        for (k, x) in [-LONG, LONG].into_iter().enumerate() {
            upright(i + 80 + 30 * k, x, z, roof(z), false);
        }
    }
    let lintel = FRONT - 0.3;
    board(
        wood,
        at(-1.7, lintel, -DEEP),
        at(1.1, lintel, -DEEP),
        Vec2::new(0.03, 0.10),
    );
    iron(&mut parts[Steel as usize], at);
}

/// Its roof.
fn iron(steel: &mut Parts, at: impl Fn(f32, f32, f32) -> Vec3) {
    let ridge = |i: i32, z: f32| {
        let up = if i % 2 == 0 { 0.016 } else { -0.016 };
        at(-LONG - 0.25 + i as f32 * WAVE, roof(z) + 0.07 + up, z)
    };
    let (near, far) = (-DEEP - 0.4, DEEP + 0.3);
    for i in 0..((LONG * 2.0 + 0.5) / WAVE) as i32 {
        let corners = [
            ridge(i, near),
            ridge(i + 1, near),
            ridge(i + 1, far),
            ridge(i, far),
        ];
        let (u, v) = (i as f32 * WAVE / 1.9, 4.1 / 1.9);
        let w = u + WAVE / 1.9;
        side(
            steel,
            corners,
            [[u, 0.0], [w, 0.0], [w, v], [u, v]],
            Vec3::Y,
        );
    }
}

/// An upright board; `a` and `b` are half its width and thickness.
fn standing(wood: &mut Parts, low: Vec3, high: Vec3, a: Vec3, b: Vec3) {
    let own = dice((low.x.abs() * 97.0) as usize, 15);
    let long = low.distance(high) / 1.3;
    for (out, over) in [(b, a), (a, b), (-b, a), (-a, b)] {
        let corners = [
            low + out - over,
            low + out + over,
            high + out + over,
            high + out - over,
        ];
        let wide = own + over.length() * 1.5;
        let uvs = [
            [own, own],
            [wide, own],
            [wide, own + long],
            [own, own + long],
        ];
        side(wood, corners, uvs, out);
    }
}
