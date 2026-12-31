//! A small white lighthouse with a red cap. The light itself is in `crate::lighthouse`.

use super::Parts;
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

/// Its lamp, metres above the ground.
pub const LAMP: f32 = 11.75;

const WHITE: [f32; 3] = [0.74, 0.73, 0.69];
const RED: [f32; 3] = [0.42, 0.035, 0.025];
const STONE: [f32; 3] = [0.24, 0.23, 0.21];
const IRON: [f32; 3] = [0.035, 0.037, 0.04];
const DOOR: [f32; 3] = [0.05, 0.13, 0.11];
const LENS: [f32; 3] = [0.55, 0.60, 0.52];
const SIDES: u32 = 24;

/// Height above the ground and radius, from the foot up, and the colour from there on.
const RINGS: [(f32, f32, [f32; 3]); 13] = [
    (-1.5, 2.45, STONE),
    (0.45, 2.38, STONE),
    (0.45, 2.05, WHITE),
    (6.3, 1.62, RED),
    (8.3, 1.47, WHITE),
    (10.0, 1.35, WHITE),
    (10.35, 1.95, IRON),
    (10.5, 1.95, IRON),
    (10.5, 0.98, WHITE),
    (11.1, 0.98, WHITE),
    // The lantern's glass is left open here.
    (12.5, 1.12, RED),
    (13.35, 0.24, RED),
    (13.7, 0.02, RED),
];

fn rim(k: u32, y: f32, r: f32) -> Vec3 {
    let (sin, cos) = (k as f32 / SIDES as f32 * TAU).sin_cos();
    Vec3::new(sin * r, y, cos * r)
}

/// The wall between two rings, round to the light.
fn wall(parts: &mut Parts, place: Transform, low: (f32, f32), high: (f32, f32), colour: [f32; 3]) {
    let lean = (low.1 - high.1).atan2(high.0 - low.0);
    for k in 0..SIDES {
        let corners = [
            rim(k, low.0, low.1),
            rim(k + 1, low.0, low.1),
            rim(k + 1, high.0, high.1),
            rim(k, high.0, high.1),
        ];
        parts.quad(place, corners, [[0.0; 2]; 4], colour);
        let first = parts.normals.len() - 4;
        for (i, k) in [k, k + 1, k + 1, k].into_iter().enumerate() {
            let out = rim(k, lean.sin(), lean.cos());
            parts.normals[first + i] = (place.rotation * out).into();
        }
    }
}

/// Where its windows are: which way they look, and how high.
pub const WINDOWS: [(f32, f32); 4] = [(0.0, 3.5), (0.0, 7.3), (PI * 0.75, 5.2), (-PI * 0.6, 9.1)];
/// Half a window's width and height.
pub const PANE: Vec2 = Vec2::new(0.24, 0.40);

/// The middle of the wall `y` metres up, towards `turn`, facing out along +Z.
pub fn on_wall(turn: f32, y: f32) -> Transform {
    let r = 2.02 - (y - 0.45) * 0.0733;
    let turn = Quat::from_rotation_y(turn);
    // The wall leans inwards.
    let lean = Quat::from_rotation_x(-0.0732);
    Transform::from_translation(turn * Vec3::new(0.0, y, r)).with_rotation(turn * lean)
}

pub fn tower(parts: &mut Parts, place: Transform) {
    for pair in RINGS.windows(2) {
        let ((y0, r0, colour), (y1, r1, _)) = (pair[0], pair[1]);
        if y0 != 11.1 {
            wall(parts, place, (y0, r0), (y1, r1), colour);
        }
    }
    // Under the roof, and the lens in the middle.
    wall(parts, place, (12.5, 0.02), (12.49, 1.12), IRON);
    wall(parts, place, (11.1, 0.26), (12.3, 0.26), LENS);
    for k in 0..8 {
        let turn = Quat::from_rotation_y((k as f32 + 0.5) * TAU / 8.0);
        let bar = place * Transform::from_rotation(turn);
        let half = Vec3::new(0.03, 0.0, 0.03);
        let at = Vec3::new(0.0, 11.1, 0.95);
        parts.block(bar, at - half, at + half.with_y(1.4), IRON);
    }
    gallery(parts, place);
    for (turn, y) in WINDOWS {
        frame(parts, place * on_wall(turn, y), PANE);
    }
    door(parts, place);
}

/// The railing one leans on up there.
fn gallery(parts: &mut Parts, place: Transform) {
    const POSTS: u32 = 16;
    for k in 0..POSTS {
        let post = place
            * Transform::from_rotation(Quat::from_rotation_y(k as f32 * TAU / POSTS as f32))
            * Transform::from_xyz(0.0, 10.5, 1.86);
        parts.block(
            post,
            Vec3::new(-0.02, 0.0, -0.02),
            Vec3::new(0.02, 0.95, 0.02),
            IRON,
        );
        for y in [0.5, 0.92] {
            let long = 1.86 * (PI / POSTS as f32).tan() + 0.01;
            parts.block(
                post,
                Vec3::new(-long, y, -0.02),
                Vec3::new(long, y + 0.04, 0.02),
                IRON,
            );
        }
    }
}

/// A dark pane with a white frame round it.
fn frame(parts: &mut Parts, at: Transform, half: Vec2) {
    let (x, y) = (half.x, half.y);
    parts.block(at, Vec3::new(-x, -y, -0.2), Vec3::new(x, y, 0.05), IRON);
    for side in [-1.0, 1.0] {
        let middle = Vec3::new(side * (x + 0.04), 0.0, 0.0);
        let half = Vec3::new(0.05, y + 0.09, 0.12);
        parts.block(at, middle - half, middle + half, WHITE);
        let middle = Vec3::new(0.0, side * (y + 0.04), 0.0);
        let half = Vec3::new(x + 0.09, 0.05, 0.14);
        parts.block(at, middle - half, middle + half, STONE);
    }
}

fn door(parts: &mut Parts, place: Transform) {
    let at = place * on_wall(0.0, 1.45) * Transform::from_xyz(0.0, 0.0, 0.05);
    parts.block(
        at,
        Vec3::new(-0.45, -1.0, -0.5),
        Vec3::new(0.45, 1.0, 0.07),
        DOOR,
    );
    parts.block(
        at,
        Vec3::new(-0.6, 1.0, -0.5),
        Vec3::new(0.6, 1.16, 0.2),
        STONE,
    );
    for side in [-1.0f32, 1.0] {
        let (a, b) = (side * 0.45, side * 0.58);
        parts.block(
            at,
            Vec3::new(a.min(b), -1.0, -0.5),
            Vec3::new(a.max(b), 1.0, 0.13),
            STONE,
        );
    }
    for step in 0..3 {
        let (y, z) = (0.45 - step as f32 * 0.17, 2.75 + step as f32 * 0.32);
        parts.block(
            place,
            Vec3::new(-0.75, -1.5, 1.5),
            Vec3::new(0.75, y, z),
            STONE,
        );
    }
}
