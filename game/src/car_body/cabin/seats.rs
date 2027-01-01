//! Seats: cushions with pleats and raised sides.

use super::{FLOOR, LEATHER, PLASTIC, STEEL, ball, smooth};
use crate::car_body::shape::{Shape, leather, plastic, round, steel};
use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;

/// One cushion.
struct Pad<'a> {
    /// The middle of what one sits on or leans against, as (z, y), from end to end.
    line: &'a [(f32, f32)],
    /// Where its middle is, and half its width at the first and the last end.
    x: f32,
    wide: [f32; 2],
    thick: f32,
    /// How much higher its sides are than its middle.
    hold: f32,
    /// Pleats across, 0 for none.
    pleats: f32,
}

/// Through all points, evenly from 0 to 1.
fn along(line: &[(f32, f32)], share: f32) -> Vec2 {
    let at = |i: isize| Vec2::from(line[i.clamp(0, line.len() as isize - 1) as usize]);
    let k = share * (line.len() - 1) as f32;
    let i = (k as isize).min(line.len() as isize - 2);
    let t = k - i as f32;
    let (a, b) = (at(i), at(i + 1));
    let (from, to) = ((b - at(i - 1)) / 2.0, (at(i + 2) - a) / 2.0);
    let (t2, t3) = (t * t, t * t * t);
    a * (2.0 * t3 - 3.0 * t2 + 1.0)
        + from * (t3 - 2.0 * t2 + t)
        + b * (3.0 * t2 - 2.0 * t3)
        + to * (t3 - t2)
}

/// Columns round each edge of a pad.
const EDGE: usize = 2;

impl Pad<'_> {
    /// Columns over its front: three for each pleat.
    fn face(&self) -> usize {
        (3.0 * self.pleats) as usize + 4
    }

    /// Across it: how far out, as a share of its half width less the edge, and the edge's turn.
    fn across(&self, col: usize, wide: f32) -> Vec2 {
        let edge = (self.thick * 0.45).min(0.035);
        let flat = wide - edge;
        let turned = |side: f32, turn: f32| {
            let (sin, cos) = (turn * FRAC_PI_2).sin_cos();
            Vec2::new(side * (flat + edge * sin), edge * (cos - 1.0))
        };
        if col < EDGE {
            turned(-1.0, 1.0 - col as f32 / EDGE as f32)
        } else if col > EDGE + self.face() {
            turned(1.0, (col - EDGE - self.face()) as f32 / EDGE as f32)
        } else {
            let u = 2.0 * (col - EDGE) as f32 / self.face() as f32 - 1.0;
            Vec2::new(u * flat, 0.0)
        }
    }

    fn sew(&self, s: &mut Shape) {
        const ENDS: [f32; 4] = [0.0, 0.015, 0.055, 0.13];
        let mut ks = ENDS.to_vec();
        ks.extend((1..4).map(|i| 0.13 + 0.74 * i as f32 / 4.0));
        ks.extend(ENDS.iter().rev().map(|k| 1.0 - k));
        let cols = self.face() + 2 * EDGE + 1;
        let inside = along(self.line, 0.5);
        let front = self.out(0.5);
        let inside = inside - front * self.thick * 0.5;
        // And one more on each side, for its back.
        s.grid(ks.len(), cols + 3, inside.extend(self.x).zyx(), |r, c| {
            let k = ks[r];
            let end = round(2.0 * k - 1.0, 14.0);
            let wide = self.wide[0] + (self.wide[1] - self.wide[0]) * k;
            let mut at = if c < cols {
                self.across(c, wide)
            } else {
                let side = [1.0, -1.0, -1.0][c - cols];
                let back = if c == cols + 2 { -0.5 } else { -1.0 };
                Vec2::new(side * (wide - 0.02), self.thick * back)
            };
            let u = at.x / wide;
            if c < cols {
                let middle = 1.0 - smooth(0.52, 0.60, u.abs());
                let held = smooth(0.5, 0.85, u.abs());
                let pleat = (self.pleats * u * std::f32::consts::PI).sin().abs() - 1.0;
                let sewn = smooth(0.06, 0.12, k) * smooth(0.06, 0.12, 1.0 - k);
                at.y += self.hold * held + 0.008 * pleat * middle * sewn * self.pleats.min(1.0);
            }
            // Both ends close, rounded.
            at.y = (at.y + self.thick * 0.5) * end - self.thick * 0.5;
            at.x *= 0.9 + 0.1 * end;
            let on = along(self.line, k) + self.out(k) * at.y;
            Vec3::new(self.x + at.x, on.y, on.x)
        });
    }

    /// Away from the cushion, as (z, y).
    fn out(&self, k: f32) -> Vec2 {
        let way = along(self.line, (k + 0.02).min(1.0)) - along(self.line, (k - 0.02).max(0.0));
        way.normalize().perp()
    }
}

pub fn all(s: &mut Shape) {
    for x in [-0.33, 0.33] {
        front(s, x);
    }
    back(s);
}

fn front(s: &mut Shape, x: f32) {
    s.colour = leather(LEATHER);
    let pad = Pad {
        line: &[],
        x,
        wide: [0.205, 0.215],
        thick: 0.085,
        hold: 0.045,
        pleats: 7.0,
    };
    // From behind forwards, so that it faces up.
    Pad {
        line: &[
            (0.25, 0.345),
            (0.10, 0.335),
            (-0.08, 0.35),
            (-0.25, 0.37),
            (-0.30, 0.335),
        ],
        ..pad
    }
    .sew(s);
    // From below upwards: it faces ahead.
    Pad {
        line: &[
            (0.235, 0.35),
            (0.245, 0.50),
            (0.300, 0.75),
            (0.335, 0.93),
            (0.365, 0.985),
        ],
        wide: [0.215, 0.185],
        thick: 0.095,
        hold: 0.055,
        ..pad
    }
    .sew(s);
    Pad {
        line: &[(0.352, 1.04), (0.345, 1.09), (0.365, 1.15)],
        wide: [0.115, 0.095],
        thick: 0.06,
        hold: 0.006,
        pleats: 0.0,
        ..pad
    }
    .sew(s);
    held(s, x);
}

/// The headrest's posts, the rails, and the hinge's cover.
fn held(s: &mut Shape, x: f32) {
    s.colour = steel(STEEL);
    for out in [-0.05, 0.05] {
        let post = [
            Vec3::new(x + out, 0.93, 0.385),
            Vec3::new(x + out, 1.08, 0.385),
        ];
        s.tube(&post, 0.005, 6);
    }
    for out in [-0.17, 0.17] {
        s.cuboid(
            Vec3::new(x + out, FLOOR + 0.008, 0.0),
            Vec3::new(0.025, 0.016, 0.56),
        );
    }
    s.colour = plastic(PLASTIC);
    for out in [-0.222, 0.222] {
        ball(
            s,
            Vec3::new(x + out, 0.36, 0.25),
            Vec3::new(0.012, 0.05, 0.06),
        );
    }
}

/// One bench, for two small people or a dog.
fn back(s: &mut Shape) {
    s.colour = leather(LEATHER);
    for x in [-0.235, 0.235] {
        let pad = Pad {
            line: &[
                (1.16, 0.40),
                (1.0, 0.40),
                (0.84, 0.42),
                (0.74, 0.425),
                (0.70, 0.38),
            ],
            x,
            wide: [0.232, 0.232],
            thick: 0.11,
            hold: 0.022,
            pleats: 6.0,
        };
        pad.sew(s);
        Pad {
            line: &[(1.08, 0.41), (1.12, 0.60), (1.18, 0.80), (1.205, 0.845)],
            thick: 0.09,
            ..pad
        }
        .sew(s);
    }
}
