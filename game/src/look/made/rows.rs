//! How a guard rail, poles with wires, a fence and a wall are put together, one piece at a time.

use super::{
    Stuff::{Steel, Stone, Wood},
    shapes::{board, side, stone, tube},
};
use crate::{look::plants::unit, roadside::Parts};
use bevy::prelude::*;

pub type Three = [Parts; 3];

/// What's to the right of somebody who goes this way.
fn right_of(way: Vec3) -> Vec3 {
    Vec3::new(-way.z, 0.0, way.x).normalize_or(Vec3::X)
}

/// -1 to 1, for piece `i`.
fn dice(i: usize, k: u32) -> f32 {
    unit(i as u32 * 16 + k, 77) * 2.0 - 1.0
}

/// The beam's section: (away from the road, up).
const SECTION: [(f32, f32); 11] = [
    (0.085, 0.425),
    (0.072, 0.440),
    (0.012, 0.470),
    (0.0, 0.485),
    (0.0, 0.520),
    (0.080, 0.580),
    (0.0, 0.640),
    (0.0, 0.675),
    (0.012, 0.690),
    (0.072, 0.720),
    (0.085, 0.735),
];

/// Metre `i` of a guard rail along `line`, away from the road at `outward` times its right.
pub fn rail(parts: &mut Three, line: &[Vec3], outward: f32, i: usize) {
    let last = line.len() - 1;
    let end = |i: usize| {
        let way = (line[(i + 1).min(last)] - line[i.max(1) - 1]).normalize();
        // Its ends go down into the ground.
        let to_end = i.min(last - i) as f32;
        let sunk = 0.8 * (1.0 - (to_end / 5.0).min(1.0)).powi(2);
        (line[i] - Vec3::Y * sunk, right_of(way) * outward)
    };
    if i < last {
        beam(
            &mut parts[Steel as usize],
            end(i),
            end(i + 1),
            i as f32,
            0.0,
        );
    }
    // Where two lengths are bolted together one lies over the other.
    if i % 4 == 2 && i < last {
        let (a, b) = (end(i), end(i + 1));
        let part = |t: f32| (a.0.lerp(b.0, t), a.1.lerp(b.1, t));
        beam(
            &mut parts[Steel as usize],
            part(0.34),
            part(0.66),
            i as f32 + 0.5,
            0.005,
        );
        for (up, along) in [(0.50, 0.42), (0.50, 0.58), (0.66, 0.42), (0.66, 0.58)] {
            let (at, away) = part(along);
            let at = at + Vec3::Y * up;
            tube(
                &mut parts[Steel as usize],
                at + away * 0.01,
                at - away * 0.018,
                (0.016, 0.012),
                6,
            );
        }
    }
    if i % 2 == 0 && i >= 3 && i + 3 <= last {
        let (at, away) = end(i);
        let post = at + away * 0.20 + Vec3::new(dice(i, 1), 0.0, dice(i, 2)) * 0.01;
        tube(
            &mut parts[Wood as usize],
            post - Vec3::Y * 0.5,
            post + Vec3::Y * (0.80 + 0.03 * dice(i, 3)),
            (0.085, 0.080),
            8,
        );
        let middle = at + Vec3::Y * 0.58;
        board(
            &mut parts[Steel as usize],
            middle + away * 0.03,
            middle + away * 0.14,
            Vec2::new(0.05, 0.08),
        );
    }
}

/// A length of the beam; `proud` is how far it stands out.
fn beam(steel: &mut Parts, a: (Vec3, Vec3), b: (Vec3, Vec3), s: f32, proud: f32) {
    let first = steel.positions.len() as u32;
    let count = SECTION.len();
    for ((at, away), along) in [(a, s), (b, s + a.0.distance(b.0))] {
        for (k, &(out, up)) in SECTION.iter().enumerate() {
            let (low, high) = (SECTION[k.max(1) - 1], SECTION[(k + 1).min(count - 1)]);
            let (wider, higher) = (high.0 - low.0, high.1 - low.1);
            let normal = (Vec3::Y * wider - away * higher).normalize();
            let p = at + away * (out - proud) + Vec3::Y * up;
            steel.positions.push(p.into());
            steel.normals.push(normal.into());
            steel
                .uvs
                .push([along * 0.45, k as f32 * 0.03 + proud * 60.0]);
            steel.colours.push([1.0; 4]);
        }
    }
    let n = count as u32;
    for k in 0..n - 1 {
        let (a, b) = (first + k, first + n + k);
        steel.indices.extend([a, b, a + 1, b, b + 1, a + 1]);
    }
}

/// Where the wires hang on pole `i`: its top, and out along its arm.
fn wires(points: &[Vec3], i: usize) -> [Vec3; 3] {
    let last = points.len() - 1;
    let way = points[(i + 1).min(last)] - points[i.max(1) - 1];
    let arm = right_of(way.with_y(0.0));
    let (top, _) = pole_ends(points, i);
    [-0.95, 0.40, 0.95].map(|out| top + arm * out - Vec3::Y * 0.32)
}

/// Its top and foot: none stands quite straight.
fn pole_ends(points: &[Vec3], i: usize) -> (Vec3, Vec3) {
    let lean = Vec3::new(dice(i, 4), 0.0, dice(i, 5)) * 0.22;
    let high = 7.9 + 0.35 * dice(i, 6);
    (points[i] + lean + Vec3::Y * high, points[i] - Vec3::Y * 0.6)
}

/// Pole `i` and its wires to the next.
pub fn pole(parts: &mut Three, points: &[Vec3], i: usize) {
    let (top, foot) = pole_ends(points, i);
    let hung = wires(points, i);
    let wood = &mut parts[Wood as usize];
    tube(wood, foot, top, (0.15, 0.095), 10);
    let arm = (hung[2] - hung[0]).normalize();
    let beam = Vec3::Y * -0.18;
    let (a, b) = (hung[0] - arm * 0.12 + beam, hung[2] + arm * 0.12 + beam);
    board(wood, a, b, Vec2::new(0.045, 0.06));
    let steel = &mut parts[Steel as usize];
    for end in [hung[0], hung[2]] {
        // Two stays hold the arm.
        let low = top - Vec3::Y * 1.15;
        board(steel, low, end.lerp(top, 0.35) + beam, Vec2::splat(0.014));
    }
    for at in hung {
        tube(
            steel,
            at + beam * 0.7,
            at + Vec3::Y * 0.02,
            (0.045, 0.030),
            7,
        );
    }
    if i + 1 < points.len() {
        for (from, to) in hung.into_iter().zip(wires(points, i + 1)) {
            wire(steel, from, to, 0.75 + 0.1 * dice(i, 7));
        }
    }
}

/// It sags this much in the middle.
fn wire(steel: &mut Parts, from: Vec3, to: Vec3, sags: f32) {
    const PIECES: i32 = 10;
    let at = |i: i32| {
        let t = i as f32 / PIECES as f32;
        from.lerp(to, t) - Vec3::Y * sags * 4.0 * t * (1.0 - t)
    };
    for i in 0..PIECES {
        tube(steel, at(i), at(i + 1), (0.012, 0.012), 3);
    }
}

/// Post `i` of a fence and its rails to the next: split wood, some of them slipped.
pub fn fence(parts: &mut Three, points: &[Vec3], i: usize) {
    let wood = &mut parts[Wood as usize];
    let post = |i: usize| {
        let lean = Vec3::new(dice(i, 1), 0.0, dice(i, 2)) * 0.06;
        (points[i], lean)
    };
    let (foot, lean) = post(i);
    let high = 1.18 + 0.07 * dice(i, 3);
    tube(
        wood,
        foot - Vec3::Y * 0.4,
        foot + lean + Vec3::Y * high,
        (0.075, 0.062),
        7,
    );
    if i + 1 >= points.len() {
        return;
    }
    let (next, leans) = post(i + 1);
    for (k, up) in [0.42, 0.74, 1.04].into_iter().enumerate() {
        let k = k as u32;
        // Now and then one is missing, or has come down at one end.
        if dice(i, 8 + k) > 0.93 {
            continue;
        }
        let slipped = if dice(i, 11 + k) > 0.90 { 0.34 } else { 0.0 };
        let a = foot + lean * up + Vec3::Y * (up - slipped);
        let b = next + leans * up + Vec3::Y * (up + 0.02 * dice(i, 14));
        let along = (b - a).normalize();
        board(
            wood,
            a - along * 0.12,
            b + along * 0.12,
            Vec2::new(0.024, 0.058 + 0.012 * dice(i, 8 + k)),
        );
    }
}

/// How high the wall's layers go, and half its width there.
const LAYERS: [(f32, f32); 4] = [(-0.3, 0.36), (0.25, 0.31), (0.55, 0.27), (0.82, 0.23)];

/// Piece `i` of a dry stone wall, with the stones that lie on top of it.
pub fn wall(parts: &mut Three, points: &[Vec3], i: usize) {
    let stones = &mut parts[Stone as usize];
    let last = points.len() - 1;
    if i >= last {
        return;
    }
    let across = |i: usize| right_of(points[(i + 1).min(last)] - points[i.max(1) - 1]);
    let corner = |i: usize, k: usize, hand: f32| {
        let (up, half) = LAYERS[k];
        let bulge = 0.05 * dice(i, k as u32 + if hand > 0.0 { 4 } else { 0 });
        let up = up + if k == 3 { 0.06 * dice(i, 9) } else { 0.0 };
        points[i] + across(i) * hand * (half + bulge) + Vec3::Y * up
    };
    let step = points[i].distance(points[i + 1]);
    let u = |i: usize| i as f32 * step / 1.6;
    for hand in [-1.0, 1.0] {
        for k in 0..3 {
            let corners = [
                corner(i, k, hand),
                corner(i + 1, k, hand),
                corner(i + 1, k + 1, hand),
                corner(i, k + 1, hand),
            ];
            let (low, high) = (-LAYERS[k].0 / 1.6, -LAYERS[k + 1].0 / 1.6);
            let uvs = [[u(i), low], [u(i + 1), low], [u(i + 1), high], [u(i), high]];
            side(stones, corners, uvs, across(i) * hand);
        }
    }
    let way = (points[i + 1] - points[i]).normalize();
    for k in 0..3u32 {
        let t = (k as f32 + 0.5 + 0.15 * dice(i, k)) / 3.0;
        let at = points[i].lerp(points[i + 1], t) + Vec3::Y * (0.87 + 0.03 * dice(i, k + 3));
        let place = Transform::from_translation(at)
            .looking_to(way, Vec3::Y)
            .with_scale(Vec3::ONE);
        let tilt = Quat::from_rotation_y(0.25 * dice(i, k + 6))
            * Quat::from_rotation_x(0.35 * dice(i, k + 9));
        let place = Transform {
            rotation: place.rotation * tilt,
            ..place
        };
        let half = Vec3::new(0.29 + 0.04 * dice(i, k + 12), 0.11, 0.17);
        stone(stones, place, half, i as u32 * 8 + k);
    }
}

/// Long boards on two crossed stands, a bench on each side. It stands along X.
pub fn table(parts: &mut Three, foot: Vec3) {
    let wood = &mut parts[Wood as usize];
    let at = |x: f32, y: f32, z: f32| foot + Vec3::new(x, y, z);
    let mut plank = |y: f32, z: f32, long: f32, wide: f32| {
        board(
            wood,
            at(-long, y, z),
            at(long, y, z),
            Vec2::new(wide, 0.022),
        );
    };
    for i in 0..5 {
        let long = 0.95 + 0.012 * dice(i, 1);
        plank(0.745, (i as f32 - 2.0) * 0.148, long, 0.068);
    }
    for z in [-0.78, -0.63, 0.63, 0.78] {
        plank(0.44, z, 0.94, 0.068);
    }
    for x in [-0.62, 0.62] {
        for side in [-1.0, 1.0] {
            let (low, high) = (at(x, -0.1, side * 0.62), at(x + 0.05, 0.72, side * 0.24));
            board(wood, low, high, Vec2::new(0.02, 0.045));
        }
        let (a, b) = (at(x, 0.395, -0.86), at(x, 0.395, 0.86));
        board(wood, a, b, Vec2::new(0.02, 0.045));
        let (a, b) = (at(x, 0.70, -0.35), at(x, 0.70, 0.35));
        board(wood, a, b, Vec2::new(0.02, 0.03));
    }
}

/// An old shed, open at the front: boards with gaps, and a roof of corrugated iron that overhangs.
pub fn shed(parts: &mut Three, foot: Vec3) {
    // Half its length and depth, and how high its front and its back are.
    const LONG: f32 = 2.6;
    const DEEP: f32 = 1.7;
    const FRONT: f32 = 2.75;
    const BACK: f32 = 2.05;
    const BOARD: f32 = 0.19;
    // It faces the road, more or less.
    let turn = Quat::from_rotation_y(-1.15);
    let at = |x: f32, y: f32, z: f32| foot + turn * Vec3::new(x, y, z);
    let roof = |z: f32| FRONT + (BACK - FRONT) * (z + DEEP) / (2.0 * DEEP);
    let wood = &mut parts[Wood as usize];
    let mut upright = |i: usize, x: f32, z: f32, top: f32, along_x: bool| {
        let out = 0.012 * dice(i, 1);
        let (dx, dz) = if along_x { (0.0, out) } else { (out, 0.0) };
        let low = -0.5 + 0.06 * dice(i, 2);
        let (a, b) = (at(x + dx, low, z + dz), at(x + dx, top, z + dz));
        let half = if along_x {
            Vec3::new(BOARD * 0.48, 0.0, 0.012)
        } else {
            Vec3::new(0.012, 0.0, BOARD * 0.48)
        };
        standing(wood, a, b, turn * half.with_z(0.0), turn * half.with_x(0.0));
    };
    let along = (LONG * 2.0 / BOARD) as usize;
    for i in 0..=along {
        let x = -LONG + i as f32 * BOARD;
        upright(i, x, DEEP, BACK, true);
        // The gate's opening.
        if !(-1.5..0.9).contains(&x) {
            upright(i + 40, x, -DEEP, FRONT, true);
        }
    }
    for i in 0..=(DEEP * 2.0 / BOARD) as usize {
        let z = -DEEP + i as f32 * BOARD;
        for (k, x) in [-LONG, LONG].into_iter().enumerate() {
            upright(i + 80 + 30 * k, x, z, roof(z), false);
        }
    }
    let lintel = FRONT - 0.3;
    board(
        wood,
        at(-1.7, lintel, -DEEP),
        at(1.1, lintel, -DEEP),
        Vec2::new(0.03, 0.10),
    );
    let steel = &mut parts[Steel as usize];
    const WAVE: f32 = 0.038;
    let ridge = |i: i32, z: f32| {
        let up = if i % 2 == 0 { 0.016 } else { -0.016 };
        at(-LONG - 0.25 + i as f32 * WAVE, roof(z) + 0.07 + up, z)
    };
    let (near, far) = (-DEEP - 0.4, DEEP + 0.3);
    for i in 0..((LONG * 2.0 + 0.5) / WAVE) as i32 {
        let corners = [
            ridge(i, near),
            ridge(i + 1, near),
            ridge(i + 1, far),
            ridge(i, far),
        ];
        let (u, v) = (i as f32 * WAVE / 1.9, 4.1 / 1.9);
        let w = u + WAVE / 1.9;
        side(
            steel,
            corners,
            [[u, 0.0], [w, 0.0], [w, v], [u, v]],
            Vec3::Y,
        );
    }
}

/// An upright board; `a` and `b` are half its width and thickness.
fn standing(wood: &mut Parts, low: Vec3, high: Vec3, a: Vec3, b: Vec3) {
    let own = dice((low.x.abs() * 97.0) as usize, 15);
    let long = low.distance(high) / 1.3;
    for (out, over) in [(b, a), (a, b), (-b, a), (-a, b)] {
        let corners = [
            low + out - over,
            low + out + over,
            high + out + over,
            high + out - over,
        ];
        let wide = own + over.length() * 1.5;
        let uvs = [
            [own, own],
            [wide, own],
            [wide, own + long],
            [own, own + long],
        ];
        side(wood, corners, uvs, out);
    }
}
