//! Beams, boards and stones with the grain of a photograph on them: `v` runs along the wood.

use crate::{look::plants::unit, roadside::Parts};
use bevy::prelude::*;
use std::f32::consts::TAU;

/// Metres that a photograph covers.
const WIDE: f32 = 1.3;

const WHITE: [f32; 3] = [1.0; 3];

/// A round beam, smooth all round, that may get thinner.
pub fn tube(parts: &mut Parts, from: Vec3, to: Vec3, (thick, thin): (f32, f32), sides: u32) {
    let along = (to - from).normalize();
    let right = along.any_orthonormal_vector();
    let ahead = along.cross(right);
    let first = parts.positions.len() as u32;
    let own = unit(from.x.to_bits(), from.z.to_bits());
    for i in 0..=sides {
        let (sin, cos) = (i as f32 / sides as f32 * TAU).sin_cos();
        let out = right * cos + ahead * sin;
        let u = own + i as f32 / sides as f32 * (TAU * thick / WIDE).max(0.2);
        for (at, radius, v) in [
            (from, thick, own),
            (to, thin, own + from.distance(to) / WIDE),
        ] {
            parts.positions.push((at + out * radius).into());
            parts.normals.push(out.into());
            parts.uvs.push([u, v]);
            parts.colours.push([1.0; 4]);
        }
    }
    for i in 0..sides {
        let a = first + i * 2;
        parts.indices.extend([a, a + 2, a + 1, a + 1, a + 2, a + 3]);
    }
}

/// Four corners in a row round it, seen from where `out` points.
pub fn side(parts: &mut Parts, mut corners: [Vec3; 4], mut uvs: [[f32; 2]; 4], out: Vec3) {
    let normal = (corners[1] - corners[0]).cross(corners[3] - corners[0]);
    if normal.dot(out) < 0.0 {
        corners.reverse();
        uvs.reverse();
    }
    parts.quad(Transform::IDENTITY, corners, uvs, WHITE);
}

/// A sawn beam from end to end: half as wide and as high as `half` says.
pub fn board(parts: &mut Parts, from: Vec3, to: Vec3, half: Vec2) {
    let along = (to - from).normalize();
    let right = along.cross(Vec3::Y).normalize_or(Vec3::X) * half.x;
    let up = right.cross(along).normalize() * half.y;
    let own = unit(from.x.to_bits(), to.z.to_bits());
    let long = from.distance(to) / WIDE;
    for (out, over) in [(up, right), (right, up), (-up, right), (-right, up)] {
        let wide = own + 2.0 * over.length() / WIDE;
        let corners = [
            from + out - over,
            from + out + over,
            to + out + over,
            to + out - over,
        ];
        let uvs = [
            [own, own],
            [wide, own],
            [wide, own + long],
            [own, own + long],
        ];
        side(parts, corners, uvs, out);
    }
    for (at, out) in [(from, -along), (to, along)] {
        let corners = [
            at - right - up,
            at + right - up,
            at + right + up,
            at - right + up,
        ];
        let w = 2.0 * half / WIDE;
        side(
            parts,
            corners,
            [
                [own, own],
                [own + w.x, own],
                [own + w.x, own + w.y],
                [own, own + w.y],
            ],
            out,
        );
    }
}

/// A rough block: no corner quite where it should be.
pub fn stone(parts: &mut Parts, place: Transform, half: Vec3, seed: u32) {
    let corner = |i: u32| {
        let sign = |bit: u32| if i >> bit & 1 == 1 { 1.0 } else { -1.0 };
        let off = |k: u32| 1.0 - 0.38 * unit(seed, i * 3 + k);
        let p = Vec3::new(sign(0) * off(0), sign(1) * off(1), sign(2) * off(2));
        place.transform_point(p * half)
    };
    let (u, v) = (unit(seed, 31), unit(seed, 37));
    for (ring, out) in [
        ([0, 1, 3, 2], Vec3::NEG_Z),
        ([4, 5, 7, 6], Vec3::Z),
        ([0, 4, 6, 2], Vec3::NEG_X),
        ([1, 5, 7, 3], Vec3::X),
        ([2, 3, 7, 6], Vec3::Y),
        ([0, 1, 5, 4], Vec3::NEG_Y),
    ] {
        let corners = ring.map(corner);
        let wide = corners[0].distance(corners[1]) / WIDE;
        let high = corners[0].distance(corners[3]) / WIDE;
        let uvs = [[u, v], [u + wide, v], [u + wide, v - high], [u, v - high]];
        side(parts, corners, uvs, place.rotation * out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_side_looks_outward() {
        let mut parts = Parts::default();
        board(
            &mut parts,
            Vec3::new(-1.0, 0.0, 0.2),
            Vec3::new(1.0, 0.0, -0.2),
            Vec2::new(0.1, 0.05),
        );
        stone(&mut parts, Transform::IDENTITY, Vec3::splat(0.3), 7);
        for (p, n) in parts.positions.iter().zip(&parts.normals) {
            assert!(Vec3::from(*p).dot(Vec3::from(*n)) > 0.0, "{p:?} {n:?}");
        }
    }
}
