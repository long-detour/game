//! The coupe's skin: where every point of its body is, by formula.

use super::{ARCH, FRONT, HALF_BASE, HALF_LENGTH, HALF_WIDTH, MID, REAR, shape::round};
use bevy::prelude::*;
use car::WHEEL_RADIUS;
use std::f32::consts::{FRAC_PI_2, PI};

/// A smooth curve through points, sorted by their first number.
pub fn curve(points: &[(f32, f32)], x: f32) -> f32 {
    let last = points.len() - 1;
    if x <= points[0].0 {
        return points[0].1;
    }
    if x >= points[last].0 {
        return points[last].1;
    }
    let i = points.iter().rposition(|p| p.0 <= x).unwrap().min(last - 1);
    let slope = |i: usize| {
        let (a, b) = (points[i.saturating_sub(1)], points[(i + 1).min(last)]);
        (b.1 - a.1) / (b.0 - a.0)
    };
    let ((x0, y0), (x1, y1)) = (points[i], points[i + 1]);
    let w = x1 - x0;
    let t = (x - x0) / w;
    let (t2, t3) = (t * t, t * t * t);
    y0 * (2.0 * t3 - 3.0 * t2 + 1.0)
        + slope(i) * w * (t3 - 2.0 * t2 + t)
        + y1 * (3.0 * t2 - 2.0 * t3)
        + slope(i + 1) * w * (t3 - t2)
}

pub const PLAN: f32 = 5.0;
pub const SECTION: f32 = 3.0;
/// The height the nose and the tail close at.
pub const CLOSE: f32 = 0.53;

pub fn along(z: f32) -> f32 {
    ((z - MID) / HALF_LENGTH).clamp(-1.0, 1.0)
}

pub fn half_width(z: f32) -> f32 {
    let u = along(z);
    (HALF_WIDTH - 0.05 * u.powi(4)) * round(u, PLAN)
}

pub fn closing(z: f32, y: f32) -> f32 {
    CLOSE + (y - CLOSE) * round(along(z), 13.0)
}

/// Bonnet, belt and boot along the middle.
pub fn top(z: f32) -> f32 {
    let line = [
        (-2.05, 0.735),
        (-1.7, 0.80),
        (-1.2, 0.855),
        (-0.6, 0.90),
        (0.4, 0.90),
        (1.3, 0.90),
        (1.8, 0.875),
        (2.15, 0.835),
    ];
    closing(z, curve(&line, z))
}

/// Where the flank ends and the shoulder begins.
pub fn shoulder(z: f32) -> f32 {
    let line = [
        (-2.05, 0.60),
        (-1.65, 0.69),
        (-1.2, 0.72),
        (1.2, 0.73),
        (1.75, 0.71),
        (2.15, 0.64),
    ];
    closing(z, curve(&line, z))
}

pub fn sill(z: f32) -> f32 {
    closing(
        z,
        curve(&[(-2.05, 0.31), (-1.6, 0.24), (1.6, 0.24), (2.15, 0.33)], z),
    )
}

/// How far from the nearer wheel's centre, seen from the side.
pub fn from_wheel(z: f32, y: f32) -> f32 {
    Vec2::new(z.abs() - HALF_BASE, y - WHEEL_RADIUS).length()
}

/// The flank's lower edge: the sill, or the wheel arch over it.
pub fn lower_edge(z: f32) -> f32 {
    let off = z.abs() - HALF_BASE;
    let arch = WHEEL_RADIUS + (ARCH * ARCH - off * off).max(0.0).sqrt();
    if off.abs() < ARCH {
        arch.max(sill(z))
    } else {
        sill(z)
    }
}

pub fn flank_x(z: f32, y: f32) -> f32 {
    let under = ((shoulder(z) - y) / 0.45).max(0.0);
    let flare = 0.022 * (-((from_wheel(z, y) - ARCH).max(0.0) / 0.06).powi(2)).exp();
    half_width(z) * (1.0 - 0.075 * under * under) + flare * round(along(z), 13.0)
}

pub fn flank(z: f32, y: f32) -> Vec3 {
    Vec3::new(flank_x(z, y), y, z)
}

/// The bonnet's raised middle: 0 beside it, 14 mm on it. Its edges catch the light.
pub fn bulge(z: f32, x: f32) -> f32 {
    let step = |from: f32, to: f32, v: f32| {
        let t = ((v - from) / (to - from)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    // Wider towards the windscreen.
    let edge = 0.25 + 0.05 * (z + 1.9).max(0.0);
    0.014
        * step(edge + 0.035, edge - 0.035, x.abs())
        * step(-1.93, -1.70, z)
        * step(-0.55, -0.68, z)
}

/// The bonnet, the boot lid and the shoulders: 0 is the flank, 1 the middle of the car.
pub fn deck(z: f32, k: f32) -> Vec3 {
    let (sin, cos) = (k * FRAC_PI_2).sin_cos();
    let (low, high) = (shoulder(z), top(z));
    let x = flank_x(z, low) * cos.max(0.0).powf(2.0 / SECTION);
    let y = low + (high - low) * sin.powf(2.0 / SECTION);
    Vec3::new(x, y + bulge(z, x), z)
}

/// A point on the deck by its `x`.
pub fn deck_at(z: f32, x: f32) -> Vec3 {
    let (low, high) = (shoulder(z), top(z));
    let k = round(x / flank_x(z, low).max(0.01), SECTION);
    Vec3::new(x, low + (high - low) * k + bulge(z, x), z)
}

/// The middle of the right headlight's glass.
pub fn headlight() -> Vec3 {
    // As far back as the middle of its well: the nose bends away there.
    Vec3::new(0.58, 0.605, skin_z(true, 0.58, 0.605) + 0.012)
}

/// Where a line along the car at `x` and `y` leaves it.
pub fn skin_z(front: bool, x: f32, y: f32) -> f32 {
    let inside = |z: f32| {
        let (low, high) = (shoulder(z), top(z));
        let wide = if y < low {
            flank_x(z, y)
        } else {
            flank_x(z, low) * round((y - low) / (high - low).max(1e-4), SECTION)
        };
        y > sill(z) && y < high && x.abs() < wide
    };
    let (mut near, mut far) = (0.0, if front { FRONT } else { REAR });
    for _ in 0..24 {
        let half = (near + far) / 2.0;
        if inside(half) {
            near = half
        } else {
            far = half
        }
    }
    near
}

/// The cabin's wall. `p` goes once round it, 0..8: 0 the middle of the windscreen, 2 of the right
/// side, 4 of the rear window, 6 of the left side. `t` goes from the belt, 0, to the roof, 1.
pub fn cabin(p: f32, t: f32) -> Vec3 {
    let front = -0.66 + 0.64 * t - 0.05 * t * t;
    let back = 1.42 - 0.62 * t - 0.06 * t * t;
    let wide = 0.735 - 0.145 * t + 0.02 * (PI * t).sin();
    let n = 5.0 - t;
    ring(p, front, back, wide, n)
        .extend(0.865 + 0.355 * t)
        .xzy()
}

/// A rounded rectangle, as (x, z).
pub fn ring(p: f32, front: f32, back: f32, wide: f32, n: f32) -> Vec2 {
    let (mid, half) = ((front + back) / 2.0, (back - front) / 2.0);
    let corner = 0.5f32.powf(1.0 / n);
    let p = (p + 1.0).rem_euclid(8.0);
    let side = (p / 2.0).floor();
    let a = (p - 2.0 * side - 1.0) * corner;
    let b = round(a, n);
    let (x, z) = match side as i32 {
        0 => (a, -b),
        1 => (b, a),
        2 => (-a, b),
        _ => (-b, -a),
    };
    Vec2::new(x * wide, mid + z * half)
}

pub fn roof(p: f32, k: f32) -> Vec3 {
    let (sin, cos) = (k * FRAC_PI_2).sin_cos();
    let edge = cabin(p, 1.0);
    let middle = Vec3::new(0.0, edge.y, (cabin(0.0, 1.0).z + cabin(4.0, 1.0).z) / 2.0);
    let mut at = middle.lerp(edge, cos.max(0.0).powf(2.0 / 2.6));
    at.y += 0.062 * sin.powf(2.0 / 2.6);
    at
}

/// Where along the car its skin has corners: even steps, closer round the arches and at both ends.
pub fn stations() -> Vec<f32> {
    let mut zs: Vec<f32> = (0..=40).map(|i| -1.95 + 0.1 * i as f32).collect();
    for axle in [-HALF_BASE, HALF_BASE] {
        zs.retain(|z| (z - axle).abs() > ARCH + 0.02);
        // Even steps round the arch, so that its sides are as smooth as its top.
        zs.extend((0..=28).map(|i| axle - ARCH * (PI * i as f32 / 28.0).cos()));
        zs.extend([axle - ARCH - 0.03, axle + ARCH + 0.03]);
    }
    zs.retain(|z| along(*z).abs() < 0.93);
    for w in [
        0.995, 0.98, 0.95, 0.91, 0.86, 0.80, 0.72, 0.62, 0.48, 0.32, 0.16, 0.0,
    ] {
        let u = round(w, PLAN);
        zs.extend([MID - HALF_LENGTH * u, MID + HALF_LENGTH * u]);
    }
    // Between the grille and the lamps, where the skin is narrow.
    for w in [0.50, 0.53, 0.55, 0.57, 0.59, 0.66, 0.69] {
        zs.push(MID - HALF_LENGTH * round(w, PLAN));
    }
    zs.extend([MID - HALF_LENGTH * 0.935, MID + HALF_LENGTH * 0.935]);
    zs.sort_by(f32::total_cmp);
    zs.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    zs
}
