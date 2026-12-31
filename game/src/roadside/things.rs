//! The things at the roadside, each in a function of its own. `place` is where it stands.

use super::{
    parts::Parts,
    sheet::{BEND_LEFT, BEND_RIGHT, CHEVRON_LEFT, CHEVRON_RIGHT, DETOUR, MILE_FACE},
};
use bevy::prelude::*;
use std::f32::consts::TAU;

pub const STEEL: [f32; 3] = [0.42, 0.43, 0.44];
pub const WOOD: [f32; 3] = [0.17, 0.105, 0.06];
pub const WHITE: [f32; 3] = [0.72, 0.71, 0.67];
pub const GREEN: [f32; 3] = [0.006, 0.105, 0.045];
pub const YELLOW: [f32; 3] = [0.80, 0.45, 0.02];
pub const ORANGE: [f32; 3] = [0.88, 0.19, 0.008];
pub const BLACK: [f32; 3] = [0.012, 0.012, 0.012];

/// A W-shaped steel beam along a line, on posts, its ends turned down into the ground.
pub fn rail(parts: &mut Parts, line: &[Vec3], outward: f32) {
    // The beam's section: (away from the road, up).
    const SECTION: [(f32, f32); 9] = [
        (0.085, 0.42),
        (0.05, 0.445),
        (0.0, 0.475),
        (0.0, 0.525),
        (0.08, 0.575),
        (0.0, 0.625),
        (0.0, 0.675),
        (0.05, 0.705),
        (0.085, 0.73),
    ];
    if line.len() < 2 {
        return;
    }
    let first = parts.positions.len() as u32;
    let count = line.len();
    let way = |i: usize| (line[(i + 1).min(count - 1)] - line[i.max(1) - 1]).normalize();
    for (i, &at) in line.iter().enumerate() {
        let along = way(i);
        let away = Vec3::new(-along.z, 0.0, along.x).normalize() * outward;
        let to_end = i.min(count - 1 - i) as f32;
        let sunk = 0.75 * (1.0 - (to_end / 5.0).min(1.0)).powi(2);
        for (k, &(out, up)) in SECTION.iter().enumerate() {
            let before = SECTION[k.max(1) - 1];
            let after = SECTION[(k + 1).min(SECTION.len() - 1)];
            let (wider, higher) = (after.0 - before.0, after.1 - before.1);
            let normal = (Vec3::Y * wider - away * higher).normalize();
            parts
                .positions
                .push((at + away * out + Vec3::Y * (up - sunk)).into());
            parts.normals.push(normal.into());
            parts.uvs.push([0.0; 2]);
            parts.colours.push([STEEL[0], STEEL[1], STEEL[2], 1.0]);
        }
    }
    let n = SECTION.len() as u32;
    for i in 0..count as u32 - 1 {
        for k in 0..n - 1 {
            let (a, b) = (first + i * n + k, first + (i + 1) * n + k);
            let quad = if outward > 0.0 {
                [a, a + 1, b, b, a + 1, b + 1]
            } else {
                [a, b, a + 1, b, b + 1, a + 1]
            };
            parts.indices.extend(quad);
        }
    }
    for i in (4..count - 4).step_by(3) {
        let along = way(i);
        let away = Vec3::new(-along.z, 0.0, along.x) * outward;
        let place = Transform::from_translation(line[i] + away * 0.17)
            .looking_to(along.with_y(0.0), Vec3::Y);
        parts.block(
            place,
            Vec3::new(-0.07, -0.5, -0.09),
            Vec3::new(0.07, 0.76, 0.09),
            WOOD,
        );
    }
}

pub fn mile_sign(solid: &mut Parts, faces: &mut Parts, place: Transform) {
    for x in [-0.95, 0.95] {
        let (from, to) = (
            Vec3::new(x - 0.06, -0.6, -0.12),
            Vec3::new(x + 0.06, 2.75, 0.0),
        );
        solid.block(place, from, to, WOOD);
    }
    let place = place * Transform::from_xyz(0.0, 1.92, 0.0);
    solid.block(
        place,
        Vec3::new(-1.36, -0.85, 0.0),
        Vec3::new(1.36, 0.85, 0.02),
        STEEL,
    );
    faces.face(place, Vec2::new(1.36, 0.85), 0.024, MILE_FACE);
}

/// How deep the things go that break off: hardly, for what stuck in the ground stays there.
const SUNK: f32 = 0.05;

pub fn bend_sign(solid: &mut Parts, faces: &mut Parts, place: Transform, left: bool) {
    solid.block(
        place,
        Vec3::new(-0.03, -SUNK, -0.05),
        Vec3::new(0.03, 2.6, 0.0),
        STEEL,
    );
    let on_sheet = if left { BEND_LEFT } else { BEND_RIGHT };
    let place = place
        * Transform::from_xyz(0.0, 2.05, 0.0)
            .with_rotation(Quat::from_rotation_z(-45f32.to_radians()));
    solid.block(
        place,
        Vec3::new(-0.38, -0.38, 0.0),
        Vec3::new(0.38, 0.38, 0.01),
        STEEL,
    );
    faces.face(place, Vec2::splat(0.38), 0.014, on_sheet);
}

pub fn chevron(solid: &mut Parts, faces: &mut Parts, place: Transform, left: bool) {
    solid.block(
        place,
        Vec3::new(-0.03, -SUNK, -0.05),
        Vec3::new(0.03, 1.8, 0.0),
        STEEL,
    );
    let on_sheet = if left { CHEVRON_LEFT } else { CHEVRON_RIGHT };
    let place = place * Transform::from_xyz(0.0, 1.45, 0.0);
    solid.block(
        place,
        Vec3::new(-0.3, -0.375, 0.0),
        Vec3::new(0.3, 0.375, 0.01),
        STEEL,
    );
    faces.face(place, Vec2::new(0.3, 0.375), 0.014, on_sheet);
}

/// Three lines on a board, on two legs.
pub fn detour(solid: &mut Parts, faces: &mut Parts, place: Transform) {
    /// Half a line's width and height, in metres.
    const LINE: Vec2 = Vec2::new(0.88, 0.16);
    for x in [-0.6, 0.6] {
        let (from, to) = (
            Vec3::new(x - 0.03, -SUNK, -0.06),
            Vec3::new(x + 0.03, 1.9, 0.0),
        );
        solid.block(place, from, to, STEEL);
    }
    let place = place * Transform::from_xyz(0.0, 1.45, 0.0);
    let half = (LINE * Vec2::new(1.0, 3.0) + 0.025).extend(0.0);
    solid.block(place, -half, half + Vec3::Z * 0.01, BLACK);
    for (i, on_sheet) in DETOUR.into_iter().enumerate() {
        let row = place * Transform::from_xyz(0.0, LINE.y * 2.0 * (1.0 - i as f32), 0.0);
        faces.face(row, LINE, 0.014, on_sheet);
    }
}

pub fn post(solid: &mut Parts, place: Transform) {
    solid.block(
        place,
        Vec3::new(-0.045, -SUNK, -0.02),
        Vec3::new(0.045, 1.0, 0.02),
        WHITE,
    );
    let amber = [0.9, 0.42, 0.05];
    solid.block(
        place,
        Vec3::new(-0.032, 0.82, 0.0),
        Vec3::new(0.032, 0.95, 0.026),
        amber,
    );
}

/// It looks to this `side`: 1 or -1.
pub fn bench(solid: &mut Parts, place: Transform, side: f32) {
    let place = place * Transform::from_rotation(Quat::from_rotation_y(side * -90f32.to_radians()));
    for x in [-0.62, 0.62] {
        solid.block(
            place,
            Vec3::new(x - 0.05, -0.3, -0.2),
            Vec3::new(x + 0.05, 0.42, 0.2),
            STEEL,
        );
        solid.block(
            place,
            Vec3::new(x - 0.04, 0.42, -0.26),
            Vec3::new(x + 0.04, 0.86, -0.2),
            STEEL,
        );
    }
    for z in [-0.19, -0.06, 0.07] {
        solid.block(
            place,
            Vec3::new(-0.85, 0.42, z),
            Vec3::new(0.85, 0.465, z + 0.11),
            WOOD,
        );
    }
    for y in [0.55, 0.71] {
        solid.block(
            place,
            Vec3::new(-0.85, y, -0.2),
            Vec3::new(0.85, y + 0.12, -0.16),
            WOOD,
        );
    }
}

/// A traffic cone.
pub fn cone(parts: &mut Parts, place: Transform) {
    const TALL: f32 = 0.72;
    /// Half its foot, which is square.
    const FOOT: f32 = 0.19;
    /// Height above the ground and radius, from the foot up, and the colour from there on.
    const RINGS: [(f32, f32, [f32; 3]); 6] = [
        (0.03, 0.135, ORANGE),
        (0.27, 0.098, WHITE),
        (0.41, 0.077, ORANGE),
        (0.50, 0.063, WHITE),
        (0.59, 0.049, ORANGE),
        (TALL, 0.028, ORANGE),
    ];
    const SIDES: usize = 12;
    let foot = Vec3::new(FOOT, 0.0, FOOT);
    parts.block(place, -foot, foot.with_y(0.03), BLACK);
    let on = |i: usize, (up, radius, _): (f32, f32, [f32; 3])| {
        let (sin, cos) = (i as f32 / SIDES as f32 * TAU).sin_cos();
        Vec3::new(sin * radius, up, cos * radius)
    };
    for ring in RINGS.windows(2) {
        let (low, high) = (ring[0], ring[1]);
        for i in 0..SIDES {
            let corners = [on(i, low), on(i + 1, low), on(i + 1, high), on(i, high)];
            parts.quad(place, corners, [[0.0; 2]; 4], low.2);
        }
    }
}
