//! A camper van for the others on the road: slow, in two colours, with curtains and a surfboard.
//! No real make. It stands on the same wheels as the coupe and is as long and as wide, so it
//! drives and dents like one. Made by tidy-pepper-76.

use super::{
    ARCH, HALF_BASE,
    coupe::{BLACK, SEAM, SEAT, Shapes},
    ends::coupe_bumpers,
    shape::{Shape, cloth, hex},
    skin::ring,
};
use crate::drivers::Place;
use bevy::prelude::*;
use car::WHEEL_RADIUS;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const LOW: f32 = 0.27;
/// How thick its walls are, and their colour inside.
const THICK: f32 = 0.02;
/// Its lower edge, just over the arches.
const INSIDE: f32 = 0.74;
const LINING: u32 = 0x8d8674;
/// The chrome strip, where the colour changes.
const BELT: f32 = 1.00;
const TOP: f32 = 1.76;

/// The wall: `p` goes round it, 0..8, 0 the middle of the front, 2 of the right side.
fn wall(p: f32, y: f32) -> Vec3 {
    let up = ((y - BELT) / (TOP - BELT)).max(0.0);
    let down = ((BELT - y) / (BELT - LOW)).clamp(0.0, 1.0);
    // The front leans back above the strip, and tucks in under the bumper.
    let front = -2.05 + 0.34 * up.powf(1.3) + 0.07 * down.powi(3);
    let back = 2.13 - 0.15 * up * up - 0.05 * down.powi(3);
    let wide = 0.862 - 0.095 * up.powf(1.5) - 0.03 * down.powi(3);
    ring(p, front, back, wide, 5.0 - 0.8 * up).extend(y).xzy()
}

/// Where the wall begins: the sill, or the arch over a wheel.
fn lower(p: f32) -> f32 {
    let at = wall(p, 0.5);
    let off = at.z.abs() - HALF_BASE;
    if at.x.abs() > 0.6 && off.abs() < ARCH {
        (WHEEL_RADIUS + (ARCH * ARCH - off * off).sqrt()).max(LOW)
    } else {
        LOW
    }
}

/// Windows: where round the wall, and whether a curtain hangs in it.
const WINDOWS: [([f32; 2], bool); 9] = [
    ([-0.80, -0.03], false),
    ([0.03, 0.80], false),
    ([1.17, 1.62], false),
    ([1.70, 2.22], true),
    ([2.30, 2.82], true),
    ([3.25, 4.75], false),
    ([5.18, 5.70], true),
    ([5.78, 6.30], true),
    ([6.38, 6.83], false),
];
const SILL: f32 = BELT + 0.09;
const HEAD: f32 = TOP - 0.10;

/// All of the walls face away from here.
const MIDDLE: Vec3 = Vec3::new(0.0, 1.0, 0.04);

pub fn build() -> Shapes {
    let mut s = Shapes::default();
    walls(&mut s.paint);
    windows(&mut s);
    roof(&mut s.cream, 0.0);
    s.matte.colour = hex(LINING);
    roof(&mut s.matte, THICK);
    trim(&mut s);
    underside(&mut s.matte);
    inside(&mut s.matte);
    board(&mut s);
    lamps(&mut s);
    ends(&mut s);
    s.bumpers = coupe_bumpers();
    s
}

/// Up to the strip.
fn walls(paint: &mut Shape) {
    // Closer together where the arches are.
    let mut around: Vec<f32> = (0..=128).map(|i| i as f32 / 16.0).collect();
    for i in 0..=1200 {
        let p = i as f32 / 150.0;
        let at = wall(p, 0.5);
        let off = (at.z.abs() - HALF_BASE).abs();
        if at.x.abs() > 0.6 && (off - ARCH).abs() < 0.05 || i % 6 == 0 && off < ARCH {
            around.push(p);
        }
    }
    around.sort_by(f32::total_cmp);
    around.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
    let last = around.len() - 1;
    paint.grid(9, last + 1, MIDDLE, |r, c| {
        let p = around[c];
        let low = lower(p);
        wall(p, low + (BELT - low) * r as f32 / 8.0)
    });
}

fn windows(s: &mut Shapes) {
    // Cream above the strip, in pieces round the windows.
    let mut from = WINDOWS[8].0[1] - 8.0;
    for (p, curtain) in WINDOWS {
        s.matte.colour = hex(LINING);
        // Outside, and what one sees of it through the windows.
        for (wall, low, inward) in [(&mut s.cream, BELT, 0.0), (&mut s.matte, INSIDE, THICK)] {
            patch(wall, [from, p[0]], [low, TOP], inward);
            patch(wall, p, [low, SILL], inward);
            patch(wall, p, [HEAD, TOP], inward);
        }
        let first = s.glass.positions.len();
        patch(&mut s.glass, p, [SILL, HEAD], 0.008);
        s.glass.pane(first);
        from = p[1];
        frame(&mut s.matte, p);
        if curtain {
            curtains(&mut s.matte, p);
        }
    }
}

/// A piece of the wall, or of what's a little inside it.
fn patch(shape: &mut Shape, p: [f32; 2], y: [f32; 2], inward: f32) {
    // Nobody sees the bends of the inner wall from close by.
    let (rows, fine) = if inward < THICK { (4, 12.0) } else { (2, 6.0) };
    let steps = (((p[1] - p[0]) * fine) as usize).max(2);
    shape.grid(rows + 1, steps + 1, MIDDLE, |r, c| {
        let at = wall(
            p[0] + (p[1] - p[0]) * c as f32 / steps as f32,
            y[0] + (y[1] - y[0]) * r as f32 / rows as f32,
        );
        let out = Vec3::new(at.x, 0.0, at.z - 0.04).normalize();
        at - out * inward
    });
}

fn frame(matte: &mut Shape, p: [f32; 2]) {
    matte.colour = hex(BLACK);
    let frame: Vec<Vec3> = (0..=48)
        .map(|i| {
            let k = i as f32 / 12.0;
            let (a, b) = match i / 12 {
                0 => (k, 0.0),
                1 => (1.0, k - 1.0),
                2 => (3.0 - k, 1.0),
                3 => (0.0, 4.0 - k),
                _ => (0.0, 0.0),
            };
            wall(p[0] + (p[1] - p[0]) * a, SILL + (HEAD - SILL) * b)
        })
        .collect();
    matte.tube(&frame, 0.011, 5);
}

/// Drawn aside, one at each end, in folds.
fn curtains(matte: &mut Shape, p: [f32; 2]) {
    matte.colour = hex(0xb5532e);
    for (a, b) in [(p[0], p[0] + 0.15), (p[1] - 0.15, p[1])] {
        matte.grid(4, 13, MIDDLE, |r, c| {
            let k = c as f32 / 12.0;
            let at = wall(a + (b - a) * k, SILL + (HEAD - SILL) * r as f32 / 3.0);
            let fold = 0.035 + 0.012 * (k * TAU * 2.5).sin();
            at - Vec3::X * at.x.signum() * fold
        });
    }
}

/// A shallow dome with a gutter round it, or the ceiling, this far `under` it.
fn roof(shape: &mut Shape, under: f32) {
    let (rows, cols) = if under > 0.0 { (4, 32) } else { (8, 96) };
    shape.grid(rows + 1, cols + 1, MIDDLE, |r, c| {
        let (sin, cos) = (r as f32 / rows as f32 * FRAC_PI_2).sin_cos();
        let edge = wall(8.0 * c as f32 / cols as f32, TOP);
        let centre = Vec3::new(0.0, TOP, 0.12);
        centre.lerp(edge, cos.max(0.0).powf(0.62)) + Vec3::Y * (0.15 * sin.powf(0.8) - under)
    });
    if under > 0.0 {
        return;
    }
    let gutter: Vec<Vec3> = (0..=96)
        .map(|i| wall(i as f32 / 12.0, TOP) * Vec3::new(1.006, 1.0, 1.004))
        .collect();
    shape.tube(&gutter, 0.017, 6);
}

fn trim(s: &mut Shapes) {
    // Chrome round the belt, and seams of the doors.
    let strip: Vec<Vec3> = (0..=128).map(|i| wall(i as f32 / 16.0, BELT)).collect();
    s.chrome.tube(&strip, 0.013, 6);
    s.matte.colour = hex(SEAM);
    for p in [1.13, 1.66, 2.26, 6.34, 6.87] {
        let seam: Vec<Vec3> = (0..=16)
            .map(|i| wall(p, lower(p) + (TOP - 0.04 - lower(p)) * i as f32 / 16.0))
            .collect();
        s.matte.tube(&seam, 0.004, 4);
    }
    for (p, side) in [(1.59, 1.0), (6.41, -1.0)] {
        let handle = [-0.05, 0.05].map(|z| wall(p, 0.90) + Vec3::new(0.022 * side, 0.0, z));
        s.chrome.tube(&handle, 0.010, 6);
        let foot = wall(if side > 0.0 { 1.14 } else { 6.86 }, BELT + 0.12);
        let mirror = foot + Vec3::new(0.13 * side, 0.10, -0.04);
        s.chrome.tube(&[foot, mirror], 0.008, 6);
        s.chrome.ellipsoid(mirror, Vec3::new(0.065, 0.085, 0.022));
    }
}

fn underside(matte: &mut Shape) {
    // The arches' black insides, the floor and what stands on it.
    matte.colour = hex(BLACK);
    for side in [-1.0, 1.0] {
        for axle in [-HALF_BASE, HALF_BASE] {
            matte.grid(2, 25, Vec3::new(0.0, 2.0, axle), |r, c| {
                let (sin, cos) = (PI * c as f32 / 24.0).sin_cos();
                let y = WHEEL_RADIUS - 0.06 + (ARCH + 0.06) * sin;
                let x = if r == 0 { 0.852 } else { 0.48 };
                Vec3::new(x * side, y, axle - ARCH * cos)
            });
        }
    }
    matte.cuboid(Vec3::new(0.0, 0.52, 0.04), Vec3::new(0.96, 0.46, 3.9));
    matte.cuboid(Vec3::new(0.0, 0.33, 0.0), Vec3::new(1.62, 0.12, 1.75));
}

fn inside(matte: &mut Shape) {
    matte.colour = hex(0x2a2018);
    matte.cuboid(Vec3::new(0.0, 0.90, 0.04), Vec3::new(1.52, 0.10, 3.45));
    matte.colour = cloth(SEAT);
    for x in [-0.40, 0.40] {
        matte.ellipsoid(Vec3::new(x, 1.12, -0.86), Vec3::new(0.24, 0.27, 0.08));
    }
    let rim = Place::camper().rim;
    let ring: Vec<Vec3> = (0..=24)
        .map(|i| {
            let (sin, cos) = (TAU * i as f32 / 24.0).sin_cos();
            rim.transform_point(Vec3::new(cos, sin, 0.0))
        })
        .collect();
    matte.colour = hex(BLACK);
    matte.tube(&ring, 0.013, 6);
    // Its spokes, and the column it stands on.
    let [left, right, hub] = [Vec3::X, Vec3::NEG_X, Vec3::ZERO].map(|p| rim.transform_point(p));
    matte.tube(&[left, hub, right], 0.011, 5);
    matte.tube(&[hub, Vec3::new(hub.x, 0.90, hub.z - 0.12)], 0.022, 6);
}

fn board(s: &mut Shapes) {
    // The board on the roof, on two bars.
    let roof = TOP + 0.15;
    for z in [-0.55, 0.75] {
        s.chrome.tube(
            &[
                Vec3::new(-0.70, TOP + 0.03, z),
                Vec3::new(-0.62, roof + 0.05, z),
                Vec3::new(0.62, roof + 0.05, z),
                Vec3::new(0.70, TOP + 0.03, z),
            ],
            0.014,
            6,
        );
    }
    let board = Vec3::new(0.20, roof + 0.10, 0.10);
    s.matte.colour = hex(0xe9dcc0);
    s.matte.ellipsoid(board, Vec3::new(0.27, 0.032, 1.28));
    s.matte.colour = hex(0x2f7f86);
    s.matte
        .ellipsoid(board + Vec3::Y * 0.004, Vec3::new(0.055, 0.034, 1.24));
}

fn lamps(s: &mut Shapes) {
    // Lamps where the coupe has them, so that their light on the road fits.
    for side in [-1.0, 1.0] {
        let p = 0.98 * side;
        let near = wall(if p < 0.0 { p + 8.0 } else { p }, 0.62);
        let z = near.z.min(-1.90) - 0.03;
        let at = Vec3::new(0.59 * side, 0.62, z);
        s.chrome.tube(&[at + Vec3::Z * 0.20, at], 0.118, 28);
        s.lens.ellipsoid(at, Vec3::new(0.10, 0.10, 0.03));
        // The dark behind each lamp, for when its glass is gone.
        s.matte.colour = hex(BLACK);
        s.matte
            .ellipsoid(at + Vec3::Z * 0.014, Vec3::new(0.097, 0.097, 0.026));
        // On the wall itself, at their own height.
        let (front, rear) = (wall(p.rem_euclid(8.0), 0.80), wall(4.0 - 0.80 * side, 0.91));
        for at in [front, rear] {
            s.amber.ellipsoid(at, Vec3::new(0.060, 0.038, 0.034));
        }
        let back = wall(4.0 - 0.80 * side, 0.74);
        let lamp = Vec3::new(0.67 * side, 0.74, back.z + 0.015);
        s.tail.ellipsoid(lamp, Vec3::new(0.062, 0.125, 0.030));
        s.matte
            .ellipsoid(lamp - Vec3::Z * 0.012, Vec3::new(0.060, 0.120, 0.027));
        for y in [-0.05, 0.05] {
            s.bulbs.ellipsoid(
                lamp + Vec3::new(0.0, y, 0.022),
                Vec3::new(0.030, 0.030, 0.012),
            );
        }
    }
}

fn ends(s: &mut Shapes) {
    // A grille of three bars, the plate, and the engine's slots at the back.
    for i in 0..3 {
        let y = 0.66 + 0.05 * i as f32;
        let bar: Vec<Vec3> = (0..=8)
            .map(|i| wall((-0.36 + 0.09 * i as f32 + 8.0) % 8.0, y) - Vec3::Z * 0.008)
            .collect();
        s.chrome.tube(&bar, 0.007, 5);
    }
    s.matte.colour = hex(0xb9b4a4);
    let plate = wall(4.0, 0.62).z + 0.012;
    s.matte
        .cuboid(Vec3::new(0.0, 0.62, plate), Vec3::new(0.50, 0.11, 0.012));
    s.matte.colour = hex(BLACK);
    for i in 0..6 {
        let x = -0.205 + 0.07 * i as f32 + if i > 2 { 0.06 } else { 0.0 };
        s.matte.cuboid(
            Vec3::new(x, 0.62, plate + 0.005),
            Vec3::new(0.038, 0.056, 0.012),
        );
        let y = 0.76 + 0.03 * i as f32;
        s.matte.tube(
            &[-0.30, 0.30].map(|x: f32| Vec3::new(x, y, wall(4.0 - x, y).z + 0.002)),
            0.006,
            4,
        );
    }
}
