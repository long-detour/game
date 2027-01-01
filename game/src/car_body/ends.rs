//! The coupe's tail with all that is on it, its bumpers and its wheels.

use super::{
    FRONT, HALF_WIDTH, REAR,
    coupe::{BLACK, BUMPERS, Shapes},
    shape::{Shape, hex, rubber},
    skin::{ring, skin_z},
};
use bevy::prelude::*;
use car::WHEEL_RADIUS;
use std::f32::consts::{PI, TAU};

/// Tail lamps, bumpers, plate, exhaust. The nose is in nose.rs.
pub fn ends(s: &mut Shapes) {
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
        let at = Vec3::new(0.76 * side, 0.64, skin_z(false, 0.76, 0.64));
        s.amber.ellipsoid(at, Vec3::new(0.055, 0.036, 0.032));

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
                // Closer together at its ends, which are round.
                let a = 1.16 * (i as f32 / 40.0 * PI - PI / 2.0).sin();
                let p = if front { a } else { 4.0 - a };
                let at = ring(p, FRONT - 0.045, REAR + 0.045, HALF_WIDTH + 0.028, 6.0);
                Vec3::new(at.x, middle.y, at.y) - middle
            })
            .collect();
        bumpers[end].ribbon(&path, 0.05, 0.022);
        // Two horns on it, which meet a wall first.
        for x in [-0.33, 0.33] {
            let out = if front { -0.016 } else { 0.016 };
            bumpers[end].ellipsoid(Vec3::new(x, 0.004, out), Vec3::new(0.024, 0.074, 0.034));
        }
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
    (tyre(), rim())
}

/// With its tread, and the brake inside it.
fn tyre() -> Shape {
    let mut tyre = Shape::default();
    let r = WHEEL_RADIUS;
    tyre.colour = rubber(0x101011);
    tyre.lathe(
        &[
            (-0.085, 0.205),
            (-0.096, 0.235),
            (-0.099, 0.27),
            (-0.092, 0.300),
            (-0.078, r - 0.004),
            (-0.050, r),
            (-0.046, r - 0.007),
            (-0.042, r),
            (-0.018, r),
            (-0.014, r - 0.007),
            (-0.010, r),
            (0.010, r),
            (0.014, r - 0.007),
            (0.018, r),
            (0.042, r),
            (0.046, r - 0.007),
            (0.050, r),
            (0.078, r - 0.004),
            (0.092, 0.300),
            (0.099, 0.27),
            (0.096, 0.235),
            (0.085, 0.205),
        ],
        40,
    );
    // The dark behind the spokes, and the brake's disc before it.
    tyre.colour = hex(0x060606);
    tyre.lathe(&[(-0.030, 0.205), (-0.034, 0.001)], 24);
    tyre.colour = hex(0x77736e);
    tyre.lathe(&[(-0.005, 0.158), (0.006, 0.157), (0.006, 0.085)], 32);
    tyre.colour = hex(0x2a2826);
    tyre.lathe(&[(0.006, 0.086), (0.022, 0.080), (0.022, 0.001)], 20);
    tyre
}

fn rim() -> Shape {
    let mut rim = Shape {
        colour: LinearRgba::rgb(0.55, 0.55, 0.56),
        ..default()
    };
    rim.lathe(
        &[
            (0.028, 0.192),
            (0.070, 0.196),
            (0.088, 0.203),
            (0.091, 0.211),
            (0.084, 0.216),
        ],
        40,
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
        // Flat, narrow in the middle, and wider where it meets the hub and the rim.
        let path: Vec<Vec3> = (0..=8)
            .map(|i| i as f32 / 8.0)
            .map(|k| {
                turn * Vec3::new(
                    0.060 + 0.010 * (1.0 - k) - 0.004 * k,
                    0.045 + 0.152 * k,
                    0.0,
                )
            })
            .collect();
        rim.bar(&path, 10, |i| {
            let k = i as f32 / 4.0 - 1.0;
            let wide = 0.0125 + 0.009 * k * k;
            Vec2::new(0.010, wide)
        });
    }
    // What holds it on, and a cap.
    for i in 0..4 {
        let (sin, cos) = (TAU * (i as f32 + 0.5) / 4.0).sin_cos();
        rim.ellipsoid(
            Vec3::new(0.073, 0.038 * cos, 0.038 * sin),
            Vec3::new(0.010, 0.0085, 0.0085),
        );
    }
    rim
}
