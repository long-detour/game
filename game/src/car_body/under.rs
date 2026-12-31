//! What a car looks like from below, for the moments when you get to see it: when it goes down in a
//! lake, or over on its roof.

use super::{
    ARCH, FRONT, HALF_BASE, REAR,
    shape::{Shape, hex},
    skin::{flank_x, sill},
};
use bevy::prelude::*;

const FLOOR: u32 = 0x5a5c60;
const STEEL: u32 = 0x808287;
const TANK: u32 = 0x6e6c68;
const RUST: u32 = 0x7d6656;

/// Floor, axles, shaft, tank and exhaust. `pipe`: where the exhaust ends.
pub fn under(matte: &mut Shape, pipe: Vec3) {
    matte.colour = hex(FLOOR);
    // Before the front wheels, and behind the rear ones, as wide as the body is there.
    for end in [FRONT, REAR] {
        let from = (HALF_BASE + ARCH) * end.signum();
        matte.grid(9, 9, Vec3::Y, |r, c| {
            let z = from + (end * 0.99 - from) * r as f32 / 8.0;
            let x = flank_x(z, sill(z)) * 0.985 * (c as f32 / 4.0 - 1.0);
            Vec3::new(x, sill(z) + 0.012, z)
        });
    }
    matte.cuboid(Vec3::new(0.0, 0.268, 0.0), Vec3::new(0.94, 0.012, 3.24));
    // Pressed ribs, so that a sheet looks like one.
    for z in [-0.6, -0.2, 0.2, 0.6] {
        matte.cuboid(Vec3::new(0.0, 0.236, z), Vec3::new(1.40, 0.012, 0.05));
    }
    matte.colour = hex(STEEL);
    for z in [-HALF_BASE, HALF_BASE] {
        let (y, wide) = (0.30, 0.68);
        matte.tube(&[Vec3::new(-wide, y, z), Vec3::new(wide, y, z)], 0.034, 8);
    }
    matte.ellipsoid(Vec3::new(0.0, 0.29, HALF_BASE), Vec3::new(0.12, 0.11, 0.13));
    matte.tube(
        &[
            Vec3::new(0.0, 0.25, -0.75),
            Vec3::new(0.0, 0.265, HALF_BASE),
        ],
        0.03,
        8,
    );
    matte.colour = hex(TANK);
    matte.cuboid(Vec3::new(0.24, 0.325, 1.74), Vec3::new(0.56, 0.10, 0.28));
    matte.colour = hex(RUST);
    let bend = Vec3::new(-0.40, 0.232, 1.10);
    matte.tube(
        &[
            Vec3::new(-0.20, 0.24, -1.10),
            Vec3::new(-0.24, 0.222, -0.70),
            bend.with_z(0.40),
            bend,
            pipe - Vec3::Z * 0.10,
        ],
        0.022,
        8,
    );
    matte.ellipsoid(bend.lerp(pipe, 0.72), Vec3::new(0.085, 0.055, 0.17));
}
