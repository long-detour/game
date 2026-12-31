//! The house and all that's in it, by the plan in `crates/road/src/cafe.rs`.

use crate::roadside::Parts;
use bevy::prelude::*;
use road::cafe::{COUNTER, DEEP, DOOR, HALF, STOOLS, TABLES};
use std::f32::consts::{FRAC_PI_2, TAU};

type Colour = [f32; 3];
const RED: Colour = [0.30, 0.045, 0.03];
const WHITE: Colour = [0.72, 0.70, 0.65];
const CREAM: Colour = [0.62, 0.53, 0.38];
const TEAL: Colour = [0.05, 0.20, 0.20];
const WOOD: Colour = [0.30, 0.16, 0.07];
const STEEL: Colour = [0.42, 0.43, 0.45];
const DARK: Colour = [0.035, 0.035, 0.04];
const ROOF: Colour = [0.10, 0.10, 0.11];

/// Up to the ceiling, and where the windows begin and end.
const TALL: f32 = 3.0;
const SILL: f32 = 0.85;
const HEAD: f32 = 2.35;
/// The counter's top.
pub const BAR: f32 = 1.07;
const HERE: Transform = Transform::IDENTITY;

/// Windows in the front, from and to.
const FRONT: [(f32, f32); 4] = [(-5.2, -2.3), (-2.05, 0.75), (1.0, 2.15), (3.95, 5.2)];
/// One in each side: from the front, metres in.
const SIDE: (f32, f32) = (1.2, 4.2);

/// A wall seen from outside: `place` has its foot at 0, along +X, and +Z looks out.
fn wall(parts: &mut Parts, place: Transform, long: (f32, f32), high: (f32, f32)) {
    let mut layer = |from: f32, to: f32, colour| {
        parts.block(
            place,
            Vec3::new(long.0, high.0, from),
            Vec3::new(long.1, high.1, to),
            colour,
        );
    };
    layer(-0.02, 0.10, RED);
    layer(-0.10, -0.02, CREAM);
}

/// A wall as long as `long`, with holes from the sill to the head of its windows.
fn windowed(parts: &mut Parts, place: Transform, long: (f32, f32), windows: &[(f32, f32)]) {
    wall(parts, place, long, (HEAD, TALL));
    let mut from = long.0;
    for &(a, b) in windows {
        wall(parts, place, (from, a), (0.0, HEAD));
        wall(parts, place, (a, b), (0.0, SILL));
        from = b;
        let mut bar = |x: (f32, f32), y: (f32, f32)| {
            let (low, high) = (Vec3::new(x.0, y.0, -0.12), Vec3::new(x.1, y.1, 0.13));
            parts.block(place, low, high, WHITE);
        };
        bar((a - 0.05, a + 0.03), (SILL - 0.05, HEAD + 0.05));
        bar((b - 0.03, b + 0.05), (SILL - 0.05, HEAD + 0.05));
        bar((a, b), (SILL - 0.05, SILL + 0.03));
        bar((a, b), (HEAD - 0.03, HEAD + 0.05));
    }
    wall(parts, place, (from, long.1), (0.0, HEAD));
}

/// Where the walls stand, turned so that +Z looks out: the front, both sides and the back.
fn sides() -> [Transform; 4] {
    let turned = |x: f32, z: f32, turn: f32| {
        Transform::from_xyz(x, 0.0, z).with_rotation(Quat::from_rotation_y(turn))
    };
    [
        HERE,
        turned(HALF, 0.0, FRAC_PI_2),
        turned(-HALF, -DEEP, -FRAC_PI_2),
        turned(0.0, -DEEP, 2.0 * FRAC_PI_2),
    ]
}

pub fn stands() -> Mesh {
    let mut parts = Parts::default();
    let [front, right, left, back] = sides();
    windowed(&mut parts, front, (-HALF, DOOR.0), &FRONT[..3]);
    windowed(&mut parts, front, (DOOR.1, HALF), &FRONT[3..]);
    wall(&mut parts, front, DOOR, (HEAD, TALL));
    windowed(&mut parts, right, (0.0, DEEP), &[SIDE]);
    windowed(
        &mut parts,
        left,
        (0.0, DEEP),
        &[(DEEP - SIDE.1, DEEP - SIDE.0)],
    );
    wall(&mut parts, back, (-HALF, HALF), (0.0, TALL));
    shell(&mut parts);
    counter(&mut parts);
    furniture(&mut parts);
    parts.mesh()
}

/// The floor, the roof, the boards before the door, and the door itself, open.
fn shell(parts: &mut Parts) {
    const TILE: f32 = 0.5;
    for i in 0..(2.0 * HALF / TILE) as i32 {
        for j in 0..(DEEP / TILE) as i32 {
            let (x, z) = (-HALF + i as f32 * TILE, -j as f32 * TILE);
            let at = |dx: f32, dz: f32| Vec3::new(x + dx * TILE, 0.03, z - dz * TILE);
            let tile = [at(0.0, 0.0), at(1.0, 0.0), at(1.0, 1.0), at(0.0, 1.0)];
            let colour = if (i + j) % 2 == 0 { CREAM } else { TEAL };
            parts.quad(HERE, tile, [[0.0; 2]; 4], colour);
        }
    }
    let mut block = |from: [f32; 3], to: [f32; 3], colour| {
        parts.block(HERE, from.into(), to.into(), colour);
    };
    let wide = HALF + 0.45;
    block([-wide, TALL, -DEEP - 0.4], [wide, TALL + 0.05, 1.6], WHITE);
    block(
        [-wide, TALL + 0.05, -DEEP - 0.4],
        [wide, TALL + 0.26, 1.6],
        TEAL,
    );
    block(
        [-wide + 0.1, TALL + 0.26, -DEEP - 0.3],
        [wide - 0.1, TALL + 0.29, 1.5],
        ROOF,
    );
    for i in 0..10 {
        let z = 0.12 + 0.145 * i as f32;
        block([-HALF, -0.10, z], [HALF, 0.035, z + 0.13], WOOD);
    }
    let (a, b) = DOOR;
    for x in [a - 0.05, b - 0.01] {
        block([x, 0.0, -0.13], [x + 0.06, HEAD, 0.13], WHITE);
    }
    // It stands open, against the wall inside.
    block([b - 0.02, 0.05, -1.35], [b + 0.03, 0.95, -0.15], TEAL);
    block([b - 0.02, 2.1, -1.35], [b + 0.03, 2.25, -0.15], TEAL);
    for z in [-1.35, -0.25] {
        block([b - 0.02, 0.95, z], [b + 0.03, 2.1, z + 0.1], TEAL);
    }
}

fn counter(parts: &mut Parts) {
    let (front, end) = COUNTER;
    let mut block = |from: [f32; 3], to: [f32; 3], colour| {
        parts.block(HERE, from.into(), to.into(), colour);
    };
    let left = -HALF + 0.1;
    block([left, 0.0, front - 0.40], [end, BAR - 0.05, front], TEAL);
    block(
        [left, BAR - 0.05, front - 0.52],
        [end + 0.08, BAR, front + 0.16],
        WOOD,
    );
    block(
        [end - 0.3, 0.0, -DEEP + 0.1],
        [end, BAR - 0.05, front - 0.4],
        TEAL,
    );
    block(
        [end - 0.38, BAR - 0.05, -DEEP + 0.1],
        [end + 0.08, BAR, front - 0.52],
        WOOD,
    );
    // A rail for the feet.
    block([left, 0.18, front + 0.10], [end, 0.21, front + 0.13], STEEL);
    let back = -DEEP + 0.1;
    block([left, 0.0, back], [end - 0.4, 0.92, back + 0.5], WHITE);
    block([left, 0.92, back], [end - 0.4, 0.96, back + 0.54], WOOD);
    // The coffee machine.
    block([-3.4, 0.96, back + 0.05], [-2.5, 1.42, back + 0.45], STEEL);
    block([-3.32, 1.02, back + 0.45], [-2.58, 1.2, back + 0.47], DARK);
    for x in [-3.2, -2.95, -2.7] {
        block([x, 1.2, back + 0.45], [x + 0.05, 1.26, back + 0.58], DARK);
    }
    block([-3.4, 1.42, back + 0.05], [-2.5, 1.46, back + 0.45], RED);
    for (row, y) in [1.55, 1.95].into_iter().enumerate() {
        block([-5.0, y, back], [0.9, y + 0.035, back + 0.26], WOOD);
        for i in 0..22 {
            let pick = ((i * 7 + row * 5) % 11) as f32 / 11.0;
            let x = -4.85 + 0.26 * i as f32;
            let colour = [WHITE, CREAM, RED, TEAL, STEEL][(i * 3 + row) % 5];
            let (thin, tall) = (0.035 + 0.02 * pick, 0.09 + 0.17 * pick * row as f32);
            let y = y + 0.035;
            block(
                [x, y, back + 0.13 - thin],
                [x + 2.0 * thin, y + tall, back + 0.13 + thin],
                colour,
            );
        }
    }
}

fn furniture(parts: &mut Parts) {
    for at in STOOLS {
        post(parts, at, (0.0, 0.04), 0.19, STEEL);
        post(parts, at, (0.04, 0.66), 0.03, STEEL);
        post(parts, at, (0.66, 0.75), 0.18, RED);
    }
    for at in TABLES {
        post(parts, at, (0.0, 0.04), 0.24, STEEL);
        post(parts, at, (0.04, 0.72), 0.04, STEEL);
        let mut block = |from: [f32; 3], to: [f32; 3], colour| {
            let place = Transform::from_xyz(at.x, 0.0, at.y);
            parts.block(place, from.into(), to.into(), colour);
        };
        block([-0.42, 0.72, -0.5], [0.42, 0.76, 0.95], WHITE);
        for side in [-1.0f32, 1.0] {
            let mut across = |a: f32, b: f32, y: (f32, f32), colour| {
                let (a, b) = (a * side, b * side);
                block([a.min(b), y.0, -0.5], [a.max(b), y.1, 0.95], colour);
            };
            across(0.60, 1.05, (0.10, 0.36), DARK);
            across(0.56, 1.05, (0.36, 0.47), RED);
            across(1.00, 1.12, (0.36, 1.05), RED);
        }
    }
    for at in lamps() {
        let place = Transform::from_translation(at);
        let half = Vec3::new(0.008, 0.0, 0.008);
        parts.block(place, -half, half + Vec3::Y * (TALL - at.y), DARK);
    }
}

/// Something round that stands there.
fn post(parts: &mut Parts, at: Vec2, (low, high): (f32, f32), radius: f32, colour: Colour) {
    cone(
        parts,
        at.extend(0.0).xzy(),
        (low, high),
        (radius, radius),
        colour,
    );
}

/// Round, `radii` wide at its foot and top, and closed on top.
fn cone(parts: &mut Parts, at: Vec3, high: (f32, f32), radii: (f32, f32), colour: Colour) {
    const SIDES: u32 = 14;
    let place = Transform::from_translation(at);
    let rim = |k: u32, y: f32, r: f32| {
        let (sin, cos) = (k as f32 / SIDES as f32 * TAU).sin_cos();
        Vec3::new(sin * r, y, cos * r)
    };
    for k in 0..SIDES {
        let (a, b) = (high, radii);
        let side = [
            rim(k, a.0, b.0),
            rim(k + 1, a.0, b.0),
            rim(k + 1, a.1, b.1),
            rim(k, a.1, b.1),
        ];
        parts.quad(place, side, [[0.0; 2]; 4], colour);
        let top = Vec3::Y * a.1;
        let lid = [top, rim(k, a.1, b.1), rim(k + 1, a.1, b.1), top * 0.9999];
        parts.quad(place, lid, [[0.0; 2]; 4], colour);
    }
}

/// Where the lamps hang: over the counter and over each table.
fn lamps() -> impl Iterator<Item = Vec3> {
    let bar = [-3.9, -1.8, 0.3].map(|x| Vec3::new(x, 2.05, COUNTER.0 - 0.1));
    let tables = TABLES.map(|at| Vec3::new(at.x, 1.75, at.y + 0.2));
    bar.into_iter().chain(tables)
}

/// What glows: the lamps.
pub fn glows() -> Mesh {
    let mut parts = Parts::default();
    for at in lamps() {
        cone(&mut parts, at, (-0.16, 0.0), (0.17, 0.05), [1.0; 3]);
    }
    parts.mesh()
}

pub fn glass() -> Mesh {
    let mut parts = Parts::default();
    let [front, right, left, _] = sides();
    let mut pane = |place, (a, b): (f32, f32)| {
        let at = |x, y| Vec3::new(x, y, 0.0);
        let corners = [at(a, SILL), at(b, SILL), at(b, HEAD), at(a, HEAD)];
        parts.quad(place, corners, [[0.0; 2]; 4], [1.0; 3]);
    };
    for window in FRONT {
        pane(front, window);
    }
    pane(right, SIDE);
    pane(left, (DEEP - SIDE.1, DEEP - SIDE.0));
    parts.mesh()
}

/// A cup of coffee, on the counter before the first stool.
pub fn cup() -> Mesh {
    let mut parts = Parts::default();
    cone(&mut parts, Vec3::ZERO, (0.0, 0.012), (0.07, 0.08), WHITE);
    cone(
        &mut parts,
        Vec3::ZERO,
        (0.012, 0.085),
        (0.032, 0.044),
        WHITE,
    );
    cone(
        &mut parts,
        Vec3::ZERO,
        (0.08, 0.0865),
        (0.03, 0.038),
        [0.03, 0.013, 0.006],
    );
    let place = Transform::from_xyz(0.055, 0.05, 0.0);
    parts.block(
        place,
        Vec3::new(-0.02, -0.02, -0.006),
        Vec3::new(0.012, 0.02, 0.006),
        WHITE,
    );
    parts.mesh()
}

/// The post of the sign at the road. Behind the house for whoever comes, so that the two signs are
/// never one in front of the other.
pub const POLE: Vec3 = Vec3::new(-9.0, 0.0, 6.3);

pub fn pole() -> Mesh {
    let mut parts = Parts::default();
    let place = Transform::from_translation(POLE);
    let mut block = |from: [f32; 3], to: [f32; 3], colour| {
        parts.block(place, from.into(), to.into(), colour);
    };
    block([-0.06, -0.3, -0.06], [0.06, 3.2, 0.06], WHITE);
    block([-0.07, 3.2, -1.2], [0.07, 4.4, 1.2], TEAL);
    // The frame of the big one on the roof.
    let place = Transform::from_xyz(0.0, TALL + 0.29, 1.3);
    parts.block(
        place,
        Vec3::new(-3.6, 0.10, -0.12),
        Vec3::new(3.6, 1.45, -0.01),
        DARK,
    );
    for x in [-3.0, 0.0, 3.0] {
        let half = Vec3::new(0.04, 0.0, 0.04);
        parts.block(
            place,
            Vec3::X * x - half - Vec3::Z * 0.08,
            Vec3::X * x + half + Vec3::Y * 0.1 - Vec3::Z * 0.08,
            STEEL,
        );
    }
    parts.mesh()
}

/// Where the lit signs are, half as big as they are, and which part of the picture is on them.
pub fn signs() -> [(Transform, Vec2, usize); 4] {
    let road = |turn: f32| {
        let out = Quat::from_rotation_y(turn);
        Transform::from_translation(POLE + Vec3::Y * 3.8 + out * Vec3::Z * 0.075).with_rotation(out)
    };
    [
        (
            Transform::from_xyz(0.0, TALL + 0.29 + 0.775, 1.3),
            Vec2::new(3.5, 0.6),
            0,
        ),
        (road(FRAC_PI_2), Vec2::new(1.12, 0.53), 1),
        (road(-FRAC_PI_2), Vec2::new(1.12, 0.53), 1),
        (
            Transform::from_xyz(3.7, 1.75, -DEEP + 0.13),
            Vec2::new(1.05, 0.5),
            2,
        ),
    ]
}
