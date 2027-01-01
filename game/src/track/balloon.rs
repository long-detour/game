//! Hot-air balloons over the lap: far off, and always at the same place.

use super::{
    pieces::DARK,
    shape::{Paint, Shape},
    surface::Stuff,
};
use bevy::math::{Vec3, vec3};
use std::f32::consts::TAU;

const GORES: u32 = 16;
/// From the mouth to the crown: how high, and how wide there, metres.
const OUTLINE: [(f32, f32); 8] = [
    (0.0, 1.3),
    (2.6, 3.2),
    (5.4, 5.5),
    (8.2, 6.9),
    (10.8, 7.1),
    (13.2, 5.9),
    (14.9, 3.4),
    (15.6, 0.1),
];
/// Two colours each, by turns.
const CLOTHS: [[Paint; 2]; 3] = [
    [[0.5, 0.05, 0.03], [0.75, 0.72, 0.66]],
    [[0.05, 0.12, 0.4], [0.7, 0.45, 0.05]],
    [[0.75, 0.72, 0.66], [0.06, 0.25, 0.22]],
];

/// One whose basket hangs `up` metres over the land.
pub fn balloon(up: f32, number: u32) -> Shape {
    let mut out = Shape::default();
    out.of(Stuff::Sheet);
    let cloth = CLOTHS[number as usize % CLOTHS.len()];
    let mouth = up + 4.0;
    let at = |(y, r): (f32, f32), gore: u32| {
        let (sin, cos) = (gore as f32 / GORES as f32 * TAU).sin_cos();
        vec3(r * cos, mouth + y, r * sin)
    };
    for ring in OUTLINE.windows(2) {
        for gore in 0..GORES {
            let (a, b) = (at(ring[0], gore), at(ring[0], gore + 1));
            let (c, d) = (at(ring[1], gore + 1), at(ring[1], gore));
            out.face([a, d, c, b], cloth[gore as usize / 2 % 2]);
        }
    }
    let basket = Vec3::Y * up;
    out.block(
        basket - vec3(0.8, 0.0, 0.8),
        basket + vec3(0.8, 1.2, 0.8),
        [0.16, 0.09, 0.04],
    );
    for (x, z) in [(-0.7, -0.7), (-0.7, 0.7), (0.7, -0.7), (0.7, 0.7)] {
        let corner = basket + vec3(x, 1.2, z);
        let ring = vec3(x * 1.3, mouth, z * 1.3);
        out.beam(corner, ring, 0.06, DARK);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One sees its cloth from outside.
    #[test]
    fn its_cloth_faces_outwards() {
        let out = balloon(50.0, 0);
        let cloth = (OUTLINE.len() - 1) * GORES as usize * 4;
        for (at, normal) in out.places.iter().zip(&out.normals).take(cloth) {
            assert!(normal.dot(*at - Vec3::Y * 62.0) > 0.0, "{at} {normal}");
        }
    }
}
