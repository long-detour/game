//! The dog's head: its eyes and nose, a jaw with a tongue, and two ears.

use super::body::{BLACK, Body, CREAM, EAR, FUR, HEAD, JAW, SADDLE, ramp, tufts};
use crate::car_body::{hex, round};
use bevy::prelude::*;

pub(super) fn add(b: &mut Body) {
    b.along(
        &[
            [0.0, 0.742, -0.300, 0.034, 0.036],
            [0.0, 0.746, -0.316, 0.054, 0.052],
            [0.0, 0.750, -0.355, 0.067, 0.064],
            [0.0, 0.751, -0.395, 0.066, 0.062],
            [0.0, 0.746, -0.430, 0.056, 0.053],
            [0.0, 0.735, -0.460, 0.041, 0.039],
            [0.0, 0.727, -0.495, 0.033, 0.030],
            [0.0, 0.722, -0.535, 0.029, 0.025],
            [0.0, 0.720, -0.562, 0.023, 0.020],
        ],
        18,
    );
    b.paint(|p| {
        // The muzzle, and a blaze up between the eyes.
        let muzzle = ramp(-0.440, -0.475, p.z);
        let blaze = ramp(0.020, 0.008, p.x.abs()) * ramp(-0.36, -0.40, p.z);
        let mask = ramp(0.015, 0.03, p.x.abs()) * ramp(0.76, 0.79, p.y) * 0.5;
        let fur = hex(FUR).mix(&hex(SADDLE), mask);
        fur.mix(&hex(CREAM), muzzle.max(blaze)) * tufts(p)
    });
    b.shape.colour = hex(BLACK);
    b.blob(
        Vec3::new(0.0, 0.731, -0.566),
        Vec3::new(0.0155, 0.012, 0.012),
    );
    for side in [-1.0, 1.0] {
        b.shape.colour = hex(BLACK);
        b.blob(
            Vec3::new(0.0435 * side, 0.764, -0.4360),
            Vec3::new(0.0140, 0.0125, 0.0130),
        );
        b.shape.colour = hex(0x2a160c);
        b.blob(
            Vec3::new(0.0465 * side, 0.7645, -0.4395),
            Vec3::new(0.0100, 0.0095, 0.0105),
        );
        b.shape.colour = hex(0xffffff);
        b.blob(
            Vec3::new(0.0500 * side, 0.7705, -0.4500),
            Vec3::splat(0.0021),
        );
    }
    b.hang(|_| (HEAD, HEAD, 0.0));
    jaw(b);
    for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        ear(b, i, side);
    }
}

fn jaw(b: &mut Body) {
    b.along(
        &[
            [0.0, 0.706, -0.405, 0.036, 0.018],
            [0.0, 0.702, -0.440, 0.030, 0.015],
            [0.0, 0.699, -0.490, 0.024, 0.011],
            [0.0, 0.699, -0.535, 0.019, 0.009],
        ],
        12,
    );
    b.paint(|p| hex(CREAM) * tufts(p));
    b.shape.colour = hex(0xc8606a);
    let tongue: Vec<Vec3> = (0..=8)
        .map(|i| {
            let t = i as f32 / 8.0;
            Vec3::new(0.004 * t, 0.713 - 0.050 * t * t * t, -0.44 - 0.118 * t)
        })
        .collect();
    b.shape.bar(&tongue, 10, |i| {
        let end = round(i as f32 / 4.0 - 1.0, 4.0).max(0.05);
        Vec2::new(0.0165 * end, 0.0035 * end)
    });
    b.hang(|_| (JAW, JAW, 0.0));
}

/// Up, with the tip falling forward.
fn ear(b: &mut Body, i: usize, side: f32) {
    let (wide, long) = (7, 9);
    let back = Vec3::new(0.05 * side, 0.82, -0.30);
    for (front, near) in [(0.0, back), (-0.007, back - Vec3::Z * 0.2)] {
        b.shape.grid(long, wide, near, |r, c| {
            let t = r as f32 / (long - 1) as f32;
            let x = c as f32 / (wide - 1) as f32 * 2.0 - 1.0;
            let half = 0.031 * (1.0 - t * t).sqrt().max(0.02);
            // A cup, open to the front.
            let cup = 0.014 * (1.0 - x * x) * (1.0 - 0.5 * t);
            let falls = ramp(0.55, 1.0, t);
            Vec3::new(
                side * (0.046 + 0.020 * t) + x * half,
                0.785 + 0.088 * t - 0.034 * falls * t,
                -0.352 + cup - 0.040 * falls + front * (1.0 - x * x) * (1.0 - t * t),
            )
        });
    }
    b.paint(|p| hex(SADDLE).mix(&hex(FUR), ramp(0.82, 0.79, p.y)) * tufts(p));
    b.hang(|p| (HEAD, EAR[i], (p.y - 0.785) / 0.02));
}
