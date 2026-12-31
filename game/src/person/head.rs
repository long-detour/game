//! A head, its hair and its hat.

use super::{
    CHEST, HEAD,
    body::{Body, Clothes, Hat, blend, ring},
};
use crate::car_body::round;
use bevy::prelude::*;
use std::f32::consts::TAU;

/// The skull without its hair: height, how far back its middle is, half as wide and as deep.
const SKULL: [[f32; 4]; 13] = [
    [1.527, -0.050, 0.020, 0.018],
    [1.533, -0.044, 0.034, 0.034],
    [1.550, -0.022, 0.050, 0.062],
    [1.575, -0.008, 0.060, 0.080],
    [1.600, -0.002, 0.066, 0.088],
    [1.630, 0.004, 0.071, 0.092],
    [1.655, 0.008, 0.073, 0.093],
    [1.680, 0.010, 0.074, 0.095],
    [1.705, 0.012, 0.072, 0.093],
    [1.730, 0.014, 0.064, 0.082],
    [1.748, 0.014, 0.050, 0.064],
    [1.759, 0.014, 0.028, 0.036],
    [1.762, 0.014, 0.010, 0.012],
];

pub(super) fn add(b: &mut Body, c: &Clothes) {
    b.colour(c.skin);
    b.over(
        &[
            ring(0.0, 1.45, 0.016, 0.052, 0.054),
            ring(0.0, 1.50, 0.012, 0.050, 0.053),
            ring(0.0, 1.57, 0.012, 0.050, 0.055),
        ],
        2.0,
    );
    b.over(&SKULL.map(|[y, z, w, d]| ring(0.0, y, z, w, d)), 2.15);
    // A nose, ears, and lids over the eyes.
    let nose = [
        (1.655, -0.082),
        (1.632, -0.093),
        (1.614, -0.102),
        (1.605, -0.090),
    ]
    .map(|(y, z)| Vec3::new(0.0, y, z));
    b.shape
        .bar(&nose, 8, |k| Vec2::splat([0.006, 0.0095, 0.0135, 0.007][k]));
    for side in [-1.0, 1.0] {
        b.shape.ellipsoid(
            Vec3::new(0.074 * side, 1.635, 0.012),
            Vec3::new(0.009, 0.027, 0.017),
        );
        b.colour(0xe9e4dc);
        b.shape.ellipsoid(
            Vec3::new(0.030 * side, 1.651, -0.0775),
            Vec3::new(0.0125, 0.0068, 0.009),
        );
        b.colour(0x1a1210);
        b.shape.ellipsoid(
            Vec3::new(0.029 * side, 1.651, -0.0835),
            Vec3::new(0.0058, 0.0062, 0.004),
        );
        b.colour(c.hair);
        let brow = [0.014, 0.030, 0.046].map(|x| {
            Vec3::new(
                x * side,
                1.670 - 9.0 * (x - 0.028f32).powi(2),
                -0.086 + 7.0 * x * x,
            )
        });
        b.shape.tube(&brow, 0.0032, 6);
        b.colour(c.skin);
    }
    b.colour(0x8a4a40);
    let mouth = [-0.022, -0.011, 0.0, 0.011, 0.022]
        .map(|x: f32| Vec3::new(x, 1.583 + 6.0 * x * x, -0.0835 + 14.0 * x * x));
    b.shape.bar(&mouth, 6, |k| {
        Vec2::splat([0.001, 0.0035, 0.004, 0.0035, 0.001][k])
    });
    hair(b, c);
    hat(b, c);
    let neck = blend(HEAD, CHEST, 1.50, 0.03);
    b.hang(neck);
}

/// A shell over the skull that leaves the face free.
fn hair(b: &mut Body, c: &Clothes) {
    b.colour(c.hair);
    const ROWS: usize = 12;
    const COLS: usize = 33;
    b.shape
        .grid(ROWS, COLS, Vec3::new(0.0, 1.64, 0.01), |r, k| {
            // Round the head from the left temple over the back to the right one; at the top all meet.
            let turn = (k as f32 / (COLS - 1) as f32 - 0.5) * TAU;
            let back = turn.cos();
            let (sin, cos) = turn.sin_cos();
            // How low it reaches: over the brow in front, to the neck behind.
            let low = if back > 0.0 {
                1.60 - 0.055 * back - c.long * (0.3 + 0.7 * back)
            } else {
                1.60 + 0.105 * (-back).powf(0.45)
            };
            let up = r as f32 / (ROWS - 1) as f32;
            let y = low + (1.775 - low) * (up * std::f32::consts::FRAC_PI_2).sin();
            let half = round((y.max(1.64) - 1.64) / 0.135, 2.3);
            let thick = 1.0 + 0.6 * (1.62 - y).max(0.0);
            Vec3::new(
                sin * 0.083 * half * thick,
                y,
                0.016 + cos * 0.106 * half * thick,
            )
        });
}

fn hat(b: &mut Body, c: &Clothes) {
    match c.hat {
        Hat::None => {}
        Hat::Beanie(colour) => {
            b.colour(colour);
            b.over(
                &[
                    ring(0.0, 1.690, 0.012, 0.085, 0.108),
                    ring(0.0, 1.692, 0.012, 0.093, 0.116),
                    ring(0.0, 1.725, 0.014, 0.092, 0.115),
                    ring(0.0, 1.728, 0.014, 0.087, 0.110),
                    ring(0.0, 1.765, 0.020, 0.078, 0.098),
                    ring(0.0, 1.795, 0.028, 0.054, 0.066),
                    ring(0.0, 1.806, 0.032, 0.020, 0.026),
                ],
                2.0,
            );
        }
        Hat::Brim(colour) => {
            b.colour(colour);
            b.over(
                &[
                    ring(0.0, 1.700, 0.012, 0.165, 0.185),
                    ring(0.0, 1.706, 0.012, 0.166, 0.186),
                    ring(0.0, 1.712, 0.013, 0.095, 0.116),
                    ring(0.0, 1.760, 0.014, 0.085, 0.104),
                    ring(0.0, 1.795, 0.014, 0.074, 0.092),
                    ring(0.0, 1.803, 0.014, 0.050, 0.066),
                ],
                2.0,
            );
        }
    }
}
