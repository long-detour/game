//! The coupe's nose and tail with all that is on them, and its wheels.

use super::{
    FRONT, HALF_WIDTH, REAR,
    coupe::{BLACK, BUMPERS, Shapes},
    shape::{Shape, hex, rubber},
    skin::{ring, skin_z},
};
use bevy::prelude::*;
use car::WHEEL_RADIUS;
use std::f32::consts::TAU;

/// Nose and tail: grille, lamps, bumpers, plate, exhaust.
pub fn ends(s: &mut Shapes) {
    s.matte.colour = hex(BLACK);
    let frame = panel(&mut s.matte, true, [-0.40, 0.40], [0.525, 0.665], 0.012);
    s.chrome.tube(&frame, 0.009, 6);
    for i in 1..5 {
        let y = 0.525 + 0.028 * i as f32;
        let bar: Vec<Vec3> = (0..=12)
            .map(|i| -0.39 + 0.065 * i as f32)
            .map(|x| Vec3::new(x, y, skin_z(true, x, y) - 0.014))
            .collect();
        s.chrome.tube(&bar, 0.004, 4);
    }
    s.matte.colour = hex(0xb9b4a4);
    panel(&mut s.matte, false, [-0.26, 0.26], [0.53, 0.64], 0.020);
    s.matte.colour = hex(0x1a1a1c);
    for i in 0..7 {
        // Not letters, just the look of a plate from far away.
        if i != 3 {
            let x = -0.205 + 0.06 * i as f32;
            panel(&mut s.matte, false, [x, x + 0.038], [0.557, 0.613], 0.022);
        }
    }

    lamps(s);
    s.bumpers = coupe_bumpers();
    s.chrome.colour = LinearRgba::WHITE;
    for x in [-0.52, -0.44] {
        s.chrome.tube(
            &[Vec3::new(x, 0.285, 1.8), Vec3::new(x, 0.280, 2.15)],
            0.024,
            12,
        );
        s.matte.colour = hex(BLACK);
        s.matte
            .ellipsoid(Vec3::new(x, 0.280, 2.146), Vec3::new(0.019, 0.019, 0.008));
    }
}

fn lamps(s: &mut Shapes) {
    for side in [-1.0, 1.0] {
        let x = 0.59 * side;
        let z = skin_z(true, 0.52, 0.605) - 0.008;
        let bezel = [Vec3::new(x, 0.605, z + 0.12), Vec3::new(x, 0.605, z)];
        s.chrome.tube(&bezel, 0.098, 28);
        s.lens
            .ellipsoid(Vec3::new(x, 0.605, z), Vec3::new(0.083, 0.083, 0.022));
        // The dark behind each lamp, for when its glass is gone.
        s.matte.colour = hex(BLACK);
        s.matte.ellipsoid(
            Vec3::new(x, 0.605, z + 0.012),
            Vec3::new(0.081, 0.081, 0.018),
        );

        for (front, y) in [(true, 0.50), (false, 0.64)] {
            let at = Vec3::new(0.76 * side, y, skin_z(front, 0.76, y));
            s.amber.ellipsoid(at, Vec3::new(0.055, 0.036, 0.032));
        }

        let mut lamp = [0.44 * side, 0.70 * side];
        lamp.sort_by(f32::total_cmp);
        let frame = panel(&mut s.tail, false, lamp, [0.585, 0.695], 0.014);
        panel(&mut s.matte, false, lamp, [0.585, 0.695], 0.006);
        s.chrome.tube(&frame, 0.007, 6);
        // Two round bulbs behind each glass, and the bar between them.
        for x in [0.505, 0.635] {
            let at = Vec3::new(x * side, 0.64, skin_z(false, x, 0.64) + 0.014);
            s.bulbs.ellipsoid(at, Vec3::new(0.030, 0.030, 0.007));
            s.chrome
                .tube(&circle(at + Vec3::Z * 0.002, 0.041), 0.0035, 5);
        }
    }
}

/// A patch of the nose or tail, a little proud of it. Returns the way round its edge.
fn panel(shape: &mut Shape, front: bool, x: [f32; 2], y: [f32; 2], proud: f32) -> Vec<Vec3> {
    let out = if front { -proud } else { proud };
    let centre = Vec3::new(0.0, 0.6, 0.0);
    let edge = |x: f32, y: f32| Vec3::new(x, y, skin_z(front, x, y) + out);
    shape.grid(5, 13, centre, |r, c| {
        edge(
            x[0] + (x[1] - x[0]) * c as f32 / 12.0,
            y[0] + (y[1] - y[0]) * r as f32 / 4.0,
        )
    });
    let mut path = Vec::new();
    for i in 0..=8 {
        path.push(edge(x[0] + (x[1] - x[0]) * i as f32 / 8.0, y[0]));
    }
    for i in 0..=8 {
        path.push(edge(x[1] + (x[0] - x[1]) * i as f32 / 8.0, y[1]));
    }
    path.push(path[0]);
    path
}

pub fn coupe_bumpers() -> [Shape; 2] {
    let mut bumpers = [Shape::default(), Shape::default()];
    for (end, middle) in BUMPERS.into_iter().enumerate() {
        let front = end == 0;
        // A bar round the end, and a little way along the flanks.
        let path: Vec<Vec3> = (0..=40)
            .map(|i| {
                let a = -1.16 + 2.32 * i as f32 / 40.0;
                let p = if front { a } else { 4.0 - a };
                let at = ring(p, FRONT - 0.045, REAR + 0.045, HALF_WIDTH + 0.028, 6.0);
                Vec3::new(at.x, middle.y, at.y) - middle
            })
            .collect();
        bumpers[end].ribbon(&path, 0.05, 0.022);
    }
    bumpers
}

/// A ring that faces backward.
fn circle(centre: Vec3, radius: f32) -> Vec<Vec3> {
    (0..=24)
        .map(|i| {
            let (sin, cos) = (TAU * i as f32 / 24.0).sin_cos();
            centre + Vec3::new(cos, sin, 0.0) * radius
        })
        .collect()
}

/// A tyre and an eight-spoke rim, about the X axis, face to the right.
pub fn wheel() -> (Shape, Shape) {
    let (mut tyre, mut rim) = (Shape::default(), Shape::default());
    let r = WHEEL_RADIUS;
    tyre.colour = rubber(0x101011);
    tyre.lathe(
        &[
            (-0.085, 0.205),
            (-0.096, 0.235),
            (-0.099, 0.27),
            (-0.092, 0.300),
            (-0.078, r - 0.004),
            (-0.045, r),
            (0.0, r),
            (0.045, r),
            (0.078, r - 0.004),
            (0.092, 0.300),
            (0.099, 0.27),
            (0.096, 0.235),
            (0.085, 0.205),
        ],
        48,
    );
    // The dark behind the spokes.
    tyre.colour = hex(0x060606);
    tyre.lathe(&[(0.030, 0.205), (0.022, 0.10), (0.022, 0.001)], 24);
    rim.colour = LinearRgba::rgb(0.55, 0.55, 0.56);
    rim.lathe(
        &[
            (0.028, 0.192),
            (0.070, 0.196),
            (0.088, 0.203),
            (0.091, 0.211),
            (0.084, 0.216),
        ],
        48,
    );
    rim.lathe(
        &[
            (0.050, 0.062),
            (0.066, 0.056),
            (0.072, 0.040),
            (0.074, 0.001),
        ],
        24,
    );
    for i in 0..8 {
        let turn = Quat::from_rotation_x(TAU * i as f32 / 8.0);
        let path = [(0.056, 0.045), (0.060, 0.09), (0.056, 0.14), (0.052, 0.198)]
            .map(|(x, y)| turn * Vec3::new(x, y, 0.0));
        rim.tube(&path, 0.0165, 6);
    }
    (tyre, rim)
}
