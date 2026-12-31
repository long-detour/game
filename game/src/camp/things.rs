//! The tent, the stones and the logs, and what the fire and its light are drawn on.

use super::{LOG_OUT, LOGS, Spot};
use crate::roadside::Parts;
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use road::Road;
use std::f32::consts::{PI, TAU};

const CANVAS: [f32; 3] = [0.42, 0.20, 0.055];
const SHADED: [f32; 3] = [0.34, 0.155, 0.04];
const INSIDE: [f32; 3] = [0.16, 0.085, 0.035];
const LOG: [f32; 3] = [0.13, 0.075, 0.04];
const CUT: [f32; 3] = [0.42, 0.27, 0.13];
const STONE: [f32; 3] = [0.19, 0.18, 0.17];
const SOOT: [f32; 3] = [0.03, 0.026, 0.024];

/// Metres of ground that the fire lights, and into how many squares that's cut.
pub const LIGHTS: f32 = 6.5;
const SQUARES: u32 = 16;

/// Everything that stands there, round the fire at 0.
pub fn stands(road: &Road, spot: &Spot) -> Mesh {
    let mut parts = Parts::default();
    let ground = |x: f32, z: f32| {
        let p = spot.fire + Vec3::new(x, 0.0, z);
        road.height(p.x, p.z) - spot.fire.y
    };
    let on = |p: Vec3| p.with_y(ground(p.x, p.z));
    for k in 0..9 {
        let turn = k as f32 / 9.0 * TAU;
        let size = 0.085 + 0.03 * (k as f32 * 2.4).sin().abs();
        let at = on(Quat::from_rotation_y(turn) * Vec3::X * 0.44);
        let place = Transform::from_translation(at).with_rotation(Quat::from_euler(
            EulerRot::YXZ,
            turn * 3.0,
            0.3,
            0.2,
        ));
        let half = Vec3::new(size, size * 0.8, size * 1.2);
        parts.block(place, -half, half, if k % 3 == 0 { SOOT } else { STONE });
    }
    for k in 0..4 {
        // Leaning on one another.
        let turn = Quat::from_rotation_y(k as f32 * TAU / 4.0 + 0.3);
        let place = Transform::from_translation(Vec3::Y * 0.03)
            .with_rotation(turn * Quat::from_rotation_z(0.62));
        let half = Vec3::new(0.0, 0.035, 0.035);
        parts.block(place, Vec3::X * -0.33 - half, Vec3::X * 0.12 + half, SOOT);
    }
    // Two logs to sit on.
    for turn in LOGS {
        let out = Quat::from_rotation_y(turn) * spot.view;
        let at = on(out * LOG_OUT) + Vec3::Y * 0.14;
        let place = Transform::from_translation(at).looking_to(out, Vec3::Y);
        round_log(&mut parts, place);
    }
    tent(&mut parts, &on, spot);
    parts.mesh()
}

fn round_log(parts: &mut Parts, place: Transform) {
    const SIDES: u32 = 8;
    let rim = |k: u32, x: f32| {
        let (sin, cos) = (k as f32 / SIDES as f32 * TAU).sin_cos();
        Vec3::new(x, sin * 0.16, cos * 0.16)
    };
    for k in 0..SIDES {
        let long = [
            rim(k, -0.62),
            rim(k, 0.62),
            rim(k + 1, 0.62),
            rim(k + 1, -0.62),
        ];
        parts.quad(place, long, [[0.0; 2]; 4], LOG);
        for x in [-0.62, 0.62] {
            let end = [Vec3::X * x, rim(k, x), rim(k + 1, x), Vec3::X * x * 0.999];
            parts.quad(place, end, [[0.0; 2]; 4], CUT);
        }
    }
}

/// A ridge tent with its door towards the fire.
fn tent(parts: &mut Parts, on: &impl Fn(Vec3) -> Vec3, spot: &Spot) {
    let back = -spot.view;
    let side = Vec3::Y.cross(back);
    let at = |out: f32, along: f32, up: f32| on(back * out + side * along) + Vec3::Y * up;
    let (front, rear, wide) = (2.6, 4.8, 0.95);
    let here = Transform::IDENTITY;
    let mut sheet = |corners, colour| parts.quad(here, corners, [[0.0; 2]; 4], colour);
    let ridge = [at(front, 0.0, 1.25), at(rear, 0.0, 1.15)];
    for (hem, colour) in [(-wide, CANVAS), (wide, SHADED)] {
        let foot = [at(front, hem, -0.03), at(rear, hem, -0.03)];
        sheet([foot[0], foot[1], ridge[1], ridge[0]], colour);
        // The back, and the door, tied open.
        sheet(
            [foot[1], at(rear, 0.0, -0.03), at(rear, 0.0, 0.5), ridge[1]],
            colour,
        );
        let open = at(front, hem * 0.45, -0.03);
        sheet([foot[0], open, ridge[0].lerp(open, 0.3), ridge[0]], colour);
    }
    let floor = |out, along| at(out, along, 0.03);
    sheet(
        [
            floor(front, -wide),
            floor(front, wide),
            floor(rear, wide),
            floor(rear, -wide),
        ],
        INSIDE,
    );
    for out in [front - 0.02, rear + 0.02] {
        let foot = Transform::from_translation(at(out, 0.0, 0.0));
        let half = Vec3::new(0.018, 0.0, 0.018);
        parts.block(foot, -half, half + Vec3::Y * 1.3, LOG);
    }
}

/// The flames, as three sheets that turn to whoever looks, and the light on the ground round them.
/// uv: where on it, -1 to 1. normal: 0 for the ground, then which sheet.
pub fn burns(road: &Road, spot: &Spot) -> Mesh {
    let (mut places, mut kinds, mut uvs, mut indices) = (vec![], vec![], vec![], vec![]);
    for j in 0..=SQUARES {
        for i in 0..=SQUARES {
            let [u, v] = [i, j].map(|k| k as f32 / SQUARES as f32 * 2.0 - 1.0);
            let p = spot.fire + Vec3::new(u, 0.0, v) * LIGHTS;
            let y = road.height(p.x, p.z) - spot.fire.y + 0.035;
            places.push([u * LIGHTS, y, v * LIGHTS]);
            kinds.push([0.0, 0.0, 0.0]);
            uvs.push([u, v]);
            if i < SQUARES && j < SQUARES {
                let a = j * (SQUARES + 1) + i;
                let b = a + SQUARES + 1;
                indices.extend([a, b, a + 1, a + 1, b, b + 1]);
            }
        }
    }
    for sheet in 1..=3 {
        let first = places.len() as u32;
        for [u, v] in [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0f32]] {
            places.push([0.0; 3]);
            kinds.push([sheet as f32, 0.0, 0.0]);
            uvs.push([u, v]);
        }
        indices.extend([0, 1, 2, 0, 2, 3].map(|k| first + k));
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, places)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, kinds)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_indices(Indices::U32(indices))
}

/// How far a place leans from the fire's flat ground, for choosing it.
pub fn uneven(road: &Road, p: Vec3) -> f32 {
    let high = |q: Vec3| road.height(q.x, q.z);
    let here = high(p);
    (0..8)
        .map(|k| {
            let q = p + Quat::from_rotation_y(k as f32 * PI / 4.0) * Vec3::X * 3.0;
            (high(q) - here).abs()
        })
        .fold(0.0, f32::max)
}
