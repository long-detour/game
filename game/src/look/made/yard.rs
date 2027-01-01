//! What people put up one at a time: a table, a gate, a letterbox, the barn's base.

use super::{
    Stuff::{Steel, Stone, Wood},
    rows::{Three, dice, right_of},
    shapes::{board, side, tube},
};
use bevy::prelude::*;
use road::Row;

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

/// Five bars between two uprights and a stay across them, open, on the first of two thick posts.
pub fn gate(parts: &mut Three, row: &Row, points: &[Vec3]) {
    let Some(end) = row.leaf() else { return };
    let (hung, other) = (points[0], points[1]);
    let wood = &mut parts[Wood as usize];
    for foot in [hung, other] {
        let top = foot + Vec3::new(0.02, 1.42, -0.01);
        tube(wood, foot - Vec3::Y * 0.5, top, (0.125, 0.115), 10);
    }
    // It hangs level, as far over the ground as the hill lets it.
    let long = (end - row.points[0]).with_y(0.0);
    let way = long.normalize();
    let rise = (end.y - row.points[0].y).max(0.0);
    let at = |along: f32, up: f32| {
        let t = along / long.length();
        hung + way * along + Vec3::Y * (0.16 + up + rise * t)
    };
    let far = long.length() - 0.1;
    for up in [0.0, 0.20, 0.42, 0.68, 0.98] {
        board(wood, at(0.2, up), at(far, up), Vec2::new(0.016, 0.045));
    }
    let proud = right_of(way) * 0.034;
    for (along, half) in [(0.24, 0.05), (far * 0.5, 0.035), (far - 0.05, 0.04)] {
        let (low, high) = (at(along, -0.05), at(along, 1.06));
        tube(wood, low + proud, high + proud, (half, half), 6);
    }
    board(
        wood,
        at(0.26, 0.02) - proud,
        at(far - 0.1, 0.96) - proud,
        Vec2::new(0.014, 0.04),
    );
    let steel = &mut parts[Steel as usize];
    for up in [0.0, 0.98] {
        board(
            steel,
            at(0.08, up) + proud,
            at(0.75, up) + proud,
            Vec2::new(0.006, 0.02),
        );
    }
}

/// A tin box with a round back on a post, its door towards whoever drives up along `way`.
pub fn letterbox(parts: &mut Three, foot: Vec3, way: Vec3) {
    let way = way.with_y(0.0).normalize();
    let across = right_of(way);
    let wood = &mut parts[Wood as usize];
    board(
        wood,
        foot - Vec3::Y * 0.4,
        foot + Vec3::new(0.02, 1.08, 0.01),
        Vec2::splat(0.045),
    );
    let sits = foot + Vec3::Y * 1.09;
    board(
        wood,
        sits - way * 0.24,
        sits + way * 0.24,
        Vec2::new(0.09, 0.014),
    );
    let steel = &mut parts[Steel as usize];
    let first = steel.colours.len();
    const ROUND: usize = 8;
    // Straight walls, and half a circle over them.
    let (half, wall) = (0.088, 0.10);
    let mut section = vec![-across * half];
    section.extend((0..=ROUND).map(|i| {
        let (sin, cos) = (std::f32::consts::PI * i as f32 / ROUND as f32).sin_cos();
        Vec3::Y * (wall + half * sin) - across * half * cos
    }));
    section.push(across * half);
    let base = sits + Vec3::Y * 0.014;
    let (near, far) = (base - way * 0.25, base + way * 0.25);
    for two in section.windows(2) {
        let (a, b) = (two[0], two[1]);
        let out = (a + b) * 0.5 - Vec3::Y * wall * 0.5;
        let uvs = [[0.0, a.y], [0.5, a.y], [0.5, b.y], [0.0, b.y]].map(|[u, v]| [u * 0.6, v]);
        side(steel, [near + a, far + a, far + b, near + b], uvs, out);
        let middle = Vec3::Y * wall * 0.5;
        for (end, out) in [(near, -way), (far, way)] {
            let corners = [end + a, end + b, end + middle, end + middle];
            side(steel, corners, uvs, out);
        }
    }
    // Painted a pale blue once.
    steel.colours[first..].fill([1.25, 1.75, 2.2, 1.0]);
    let first = steel.colours.len();
    // The flag that says there's post.
    let hinge = base + across * (half + 0.006) + Vec3::Y * 0.09 + way * 0.05;
    board(
        steel,
        hinge,
        hinge + Vec3::new(0.0, 0.19, 0.001),
        Vec2::new(0.004, 0.012),
    );
    steel.colours[first..].fill([2.2, 0.35, 0.2, 1.0]);
}

/// How far the barn's floor is over the ground in its middle.
pub const FLOOR: f32 = 0.35;

/// What the barn stands on, as the hill is steep: a base of stone that reaches into the ground.
pub fn foundation(parts: &mut Three, foot: Vec3, turn: Quat) {
    // A little more than half the barn's width and length.
    let (wide, long) = (4.92, 7.80);
    const DEEP: f32 = 3.0;
    let stones = &mut parts[Stone as usize];
    let corners = [(-wide, -long), (wide, -long), (wide, long), (-wide, long)];
    for i in 0..4 {
        let at = |i: usize, y: f32| {
            let (x, z) = corners[i % 4];
            foot + turn * Vec3::new(x, y, z)
        };
        let (a, b) = (at(i, FLOOR + 0.02), at(i + 1, FLOOR + 0.02));
        let down = Vec3::Y * DEEP;
        let across = a.distance(b) / 1.6;
        let uvs = [
            [0.0, DEEP / 1.6],
            [across, DEEP / 1.6],
            [across, 0.0],
            [0.0, 0.0],
        ];
        let out = (a + b) * 0.5 - foot;
        side(stones, [a - down, b - down, b, a], uvs, out.with_y(0.0));
    }
}
