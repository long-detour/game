//! What's under the bonnet and in the boot. It's only drawn while something is open.

use super::{
    lids::{BONNET, BOOT},
    shape::{Shape, cloth, hex, plastic, rubber},
    skin::deck_at,
};
use bevy::prelude::*;
use std::f32::consts::TAU;

/// Half as wide as both are, between the wheels.
const HALF: f32 = 0.475;
/// Where the cabin begins and ends between them.
pub const CABIN: [f32; 2] = [-0.70, 1.42];
/// Below this height the wall before the cabin is further forward, for the feet.
const FEET: f32 = 0.62;
const TOES: f32 = -0.92;

const IRON: u32 = 0x3d3f42;
const STEEL: u32 = 0x8d9095;
const RUBBER: u32 = 0x0c0c0d;

/// `paint` is the colour of the body, which is painted inside as well.
pub fn bays(paint: LinearRgba) -> [Shape; 2] {
    let (mut matte, mut chrome) = (Shape::default(), Shape::default());
    let dull = LinearRgba::rgb(paint.red * 0.6, paint.green * 0.6, paint.blue * 0.6);
    matte.colour = dull;
    tub(&mut matte, [BONNET.z[0] + 0.02, TOES], 0.34);
    wall(&mut matte, BONNET.z[0] + 0.02, [0.34, 1.0]);
    wall(&mut matte, TOES, [0.34, FEET]);
    tub(&mut matte, [TOES, CABIN[0]], FEET);
    wall(&mut matte, CABIN[0], [FEET, 1.0]);
    matte.colour = dull;
    tub(&mut matte, [CABIN[1], BOOT.z[1] - 0.02], 0.42);
    wall(&mut matte, CABIN[1], [0.42, 1.0]);
    wall(&mut matte, BOOT.z[1] - 0.02, [0.42, 1.0]);
    engine(&mut matte, &mut chrome);
    round_the_engine(&mut matte, &mut chrome);
    luggage(&mut matte, &mut chrome);
    [matte, chrome]
}

/// Under the skin, where a lid lies.
fn below(z: f32, x: f32) -> f32 {
    deck_at(z, x).y - 0.034
}

/// A wall across the car, no higher than the skin.
fn wall(matte: &mut Shape, z: f32, [from, to]: [f32; 2]) {
    let inside = Vec3::new(0.0, 0.6, z + 1.0);
    matte.grid(2, 13, inside, |r, c| {
        let x = HALF * (c as f32 / 6.0 - 1.0);
        Vec3::new(x, if r == 0 { from } else { below(z, x).min(to) }, z)
    });
}

/// A trough in the body, open at both ends: its floor, its sides, and the ledge that a lid lies on.
fn tub(matte: &mut Shape, [from, to]: [f32; 2], floor: f32) {
    let inside = Vec3::new(0.0, 3.0, (from + to) / 2.0);
    let across = |z: f32| {
        let ledge = below(z, 0.61);
        [
            Vec3::new(-0.625, ledge, z),
            Vec3::new(-HALF, ledge - 0.004, z),
            Vec3::new(-HALF, floor, z),
            Vec3::new(HALF, floor, z),
            Vec3::new(HALF, ledge - 0.004, z),
            Vec3::new(0.625, ledge, z),
        ]
    };
    // Each side by itself, so that its corners are sharp.
    for side in 0..5 {
        matte.grid(9, 2, inside, |r, c| {
            across(from + (to - from) * r as f32 / 8.0)[side + c]
        });
    }
}

/// Four cylinders in a row, with a round air filter on top.
fn engine(matte: &mut Shape, chrome: &mut Shape) {
    matte.colour = hex(IRON);
    matte.cuboid(Vec3::new(0.0, 0.47, -1.20), Vec3::new(0.24, 0.26, 0.56));
    matte.cuboid(Vec3::new(0.03, 0.625, -1.20), Vec3::new(0.17, 0.07, 0.52));
    // Its cover, in the red that this maker likes.
    matte.colour = hex(0x7a1712);
    let line = |x: f32, y: f32, z: [f32; 2]| [Vec3::new(x, y, z[0]), Vec3::new(x, y, z[1])];
    let cover: Vec<Vec3> = (0..=10)
        .map(|i| Vec3::new(0.03, 0.668, -1.45 + 0.05 * i as f32))
        .collect();
    matte.ribbon(&cover, 0.034, 0.078);
    chrome.ellipsoid(
        Vec3::new(0.03, 0.704, -1.36),
        Vec3::new(0.026, 0.010, 0.026),
    );
    // The filter, beside it over the carburettor.
    matte.colour = rubber(RUBBER);
    puck(matte, Vec3::new(-0.20, 0.665, -1.16), 0.125, 0.030);
    puck(chrome, Vec3::new(-0.20, 0.700, -1.16), 0.132, 0.008);
    chrome.ellipsoid(
        Vec3::new(-0.20, 0.712, -1.16),
        Vec3::new(0.018, 0.010, 0.018),
    );
    matte.colour = hex(STEEL);
    matte.cuboid(Vec3::new(-0.19, 0.58, -1.16), Vec3::new(0.11, 0.13, 0.13));
    // The exhaust side: four pipes that come together.
    matte.colour = hex(0x6b5546);
    for i in 0..4 {
        let z = -1.40 + 0.133 * i as f32;
        let end = Vec3::new(0.25, 0.42, -1.12 + 0.03 * i as f32);
        matte.tube(
            &[
                Vec3::new(0.10, 0.60, z),
                Vec3::new(0.19, 0.60, z),
                Vec3::new(0.235, 0.53, (z + end.z) / 2.0),
                end,
            ],
            0.021,
            8,
        );
    }
    // Leads to the plugs.
    matte.colour = rubber(RUBBER);
    for i in 0..4 {
        let z = -1.40 + 0.133 * i as f32;
        matte.tube(
            &[
                Vec3::new(-0.07, 0.62, z),
                Vec3::new(-0.10, 0.70, z - 0.02),
                Vec3::new(-0.12, 0.66, -1.42),
                Vec3::new(-0.13, 0.55, -1.44),
            ],
            0.005,
            5,
        );
    }
    matte.colour = hex(0x9c5a2a);
    matte.tube(&line(-0.13, 0.555, [-1.45, -1.40]), 0.036, 10);
    // Pulleys and their belt.
    for (x, y, size) in [(0.0, 0.42, 0.075), (0.0, 0.60, 0.055), (-0.17, 0.50, 0.038)] {
        matte.colour = hex(STEEL);
        matte.ellipsoid(Vec3::new(x, y, -1.505), Vec3::new(size, size, 0.014));
    }
}

/// A flat round thing that lies.
fn puck(shape: &mut Shape, at: Vec3, radius: f32, half: f32) {
    let edge = [
        (0.0, 1.0),
        (0.92, 1.0),
        (1.0, 0.7),
        (1.0, -0.7),
        (0.92, -1.0),
        (0.0, -1.0),
    ];
    shape.grid(edge.len(), 29, at, |r, c| {
        let (sin, cos) = (TAU * (c % 28) as f32 / 28.0).sin_cos();
        let (out, up) = edge[r];
        at + Vec3::new(cos * out * radius, up * half, sin * out * radius)
    });
}

/// Radiator, battery, hoses, springs, brakes and washer water.
fn round_the_engine(matte: &mut Shape, chrome: &mut Shape) {
    matte.colour = rubber(RUBBER);
    matte.cuboid(Vec3::new(0.0, 0.52, -1.72), Vec3::new(0.62, 0.32, 0.045));
    matte.colour = hex(STEEL);
    matte.cuboid(Vec3::new(0.0, 0.685, -1.72), Vec3::new(0.64, 0.035, 0.06));
    chrome.ellipsoid(
        Vec3::new(0.12, 0.706, -1.72),
        Vec3::new(0.026, 0.012, 0.026),
    );
    // Its fan.
    matte.colour = hex(0xb9912a);
    for i in 0..5 {
        let turn = Quat::from_rotation_z(TAU * i as f32 / 5.0);
        let blade = [0.02, 0.07, 0.125].map(|y| Vec3::new(0.0, 0.52, -1.60) + turn * (Vec3::Y * y));
        matte.ribbon(&blade, 0.010, 0.026);
    }
    matte.colour = rubber(RUBBER);
    let hoses = [
        [
            Vec3::new(-0.22, 0.66, -1.70),
            Vec3::new(-0.20, 0.68, -1.60),
            Vec3::new(-0.08, 0.65, -1.52),
            Vec3::new(0.0, 0.63, -1.47),
        ],
        [
            Vec3::new(0.24, 0.40, -1.70),
            Vec3::new(0.22, 0.38, -1.60),
            Vec3::new(0.12, 0.39, -1.52),
            Vec3::new(0.05, 0.40, -1.46),
        ],
    ];
    for hose in &hoses {
        matte.tube(hose, 0.020, 8);
    }
    battery(matte);
    for x in [-0.40, 0.40] {
        // The tops of the front springs.
        matte.colour = hex(IRON);
        puck(matte, Vec3::new(x, 0.62, -1.275), 0.085, 0.035);
        chrome.ellipsoid(Vec3::new(x, 0.66, -1.275), Vec3::new(0.022, 0.014, 0.022));
    }
    // What helps you brake, before whoever drives.
    matte.colour = rubber(RUBBER);
    matte.ellipsoid(
        Vec3::new(-0.31, 0.735, -0.76),
        Vec3::new(0.085, 0.085, 0.05),
    );
    matte.colour = hex(STEEL);
    let pump = [
        Vec3::new(-0.31, 0.735, -0.80),
        Vec3::new(-0.31, 0.735, -0.94),
    ];
    matte.tube(&pump, 0.020, 8);
    matte.colour = plastic(0xd9d6c8);
    matte.cuboid(Vec3::new(-0.31, 0.775, -0.89), Vec3::new(0.06, 0.05, 0.09));
    // Washer water.
    matte.colour = plastic(0x9fb7bf);
    matte.cuboid(Vec3::new(0.39, 0.56, -1.56), Vec3::new(0.12, 0.20, 0.16));
}

fn battery(matte: &mut Shape) {
    let at = Vec3::new(0.355, 0.56, -1.05);
    matte.colour = plastic(0x141416);
    matte.cuboid(at, Vec3::new(0.21, 0.18, 0.19));
    matte.colour = hex(0xc8c4b4);
    matte.cuboid(at + Vec3::Y * 0.095, Vec3::new(0.20, 0.014, 0.18));
    for (x, colour) in [(-0.075, 0xa51d15), (0.075, 0x17181a)] {
        matte.colour = hex(colour);
        let pole = at + Vec3::new(x, 0.11, 0.045);
        matte.ellipsoid(pole, Vec3::new(0.018, 0.016, 0.018));
        let down = pole + Vec3::new(-0.10, 0.0, -0.10);
        matte.tube(
            &[
                pole,
                pole.lerp(down, 0.5) + Vec3::Y * 0.03,
                down.with_y(0.50),
            ],
            0.007,
            6,
        );
    }
}

/// Somebody is on a long way: a spare wheel, a suitcase, a blanket and a box of tools.
fn luggage(matte: &mut Shape, chrome: &mut Shape) {
    matte.colour = cloth(0x2a2522);
    matte.cuboid(Vec3::new(0.0, 0.428, 1.69), Vec3::new(0.94, 0.012, 0.52));
    matte.colour = rubber(RUBBER);
    let wheel = Vec3::new(-0.245, 0.50, 1.685);
    let tyre: Vec<Vec3> = (0..=32)
        .map(|i| (TAU * i as f32 / 32.0).sin_cos())
        .map(|(sin, cos)| wheel + Vec3::new(cos, 0.0, sin) * 0.175)
        .collect();
    matte.tube(&tyre, 0.062, 10);
    puck(chrome, wheel - Vec3::Y * 0.01, 0.125, 0.03);
    // The suitcase lies on its side.
    let case = Vec3::new(0.18, 0.53, 1.66);
    matte.colour = hex(0x6a3a1c);
    matte.cuboid(case, Vec3::new(0.42, 0.17, 0.32));
    matte.colour = hex(0x2c170c);
    for x in [-0.11, 0.11] {
        matte.cuboid(case + Vec3::X * x, Vec3::new(0.030, 0.178, 0.328));
        chrome.cuboid(
            case + Vec3::new(x, 0.02, 0.166),
            Vec3::new(0.026, 0.030, 0.006),
        );
    }
    let grip = [-0.05, -0.04, 0.04, 0.05].map(|x| {
        let out = if f32::abs(x) < 0.045 { 0.198 } else { 0.164 };
        case + Vec3::new(x, 0.0, out)
    });
    matte.tube(&grip, 0.007, 6);
    // Rolled up on top of it.
    for (i, colour) in [0x8c2f26, 0xb9a98a, 0x8c2f26].into_iter().enumerate() {
        matte.colour = cloth(colour);
        let x = 0.02 + 0.107 * i as f32;
        let roll = [Vec3::new(x, 0.675, 1.62), Vec3::new(x + 0.107, 0.675, 1.62)];
        matte.tube(&roll, 0.058, 14);
    }
    for x in [0.02, 0.341] {
        matte.colour = hex(0x74271f);
        matte.ellipsoid(Vec3::new(x, 0.675, 1.62), Vec3::new(0.006, 0.058, 0.058));
    }
}
