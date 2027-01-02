//! The coupe's face: lamps that sit in the wings, and a grille with depth.

use super::{
    HALF_LENGTH, HALF_WIDTH, MID,
    coupe::{BLACK, Shapes},
    shape::{Shape, hex, round},
    skin::{PLAN, headlight, skin_z},
};
use bevy::prelude::*;
use coach::{Fold, Outline, cut};
use std::f32::consts::TAU;

/// The hole for a headlight, metres.
const LAMP: f32 = 0.094;
/// The grille's opening: how far to each side, and from where to where upwards.
const GRILLE: (f32, [f32; 2]) = (0.42, [0.520, 0.668]);
const CORNER: f32 = 0.035;
/// How deep the grille's box is.
const DEEP: f32 = 0.055;

/// What's cut out of the nose: the grille, and a lamp on each side. Where the lamp sits takes many steps
/// to find, and it's asked for at every point of the skin.
pub struct Holes {
    grille: Outline,
    lamp: Vec3,
}

impl Holes {
    pub fn new() -> Self {
        let (half, [low, high]) = GRILLE;
        let corners = [
            Vec2::new(-half, low),
            Vec2::new(half, low),
            Vec2::new(half, high),
            Vec2::new(-half, high),
        ];
        Self {
            grille: Outline::new(&corners, CORNER),
            lamp: headlight(),
        }
    }

    /// Metres from the edge of the nearest hole, less than 0 in it.
    pub fn distance(&self, p: Vec3) -> f32 {
        if p.z > -1.6 {
            return f32::INFINITY;
        }
        let from_lamp = Vec2::new(p.x.abs() - self.lamp.x, p.y - self.lamp.y).length() - LAMP;
        from_lamp.min(self.grille.distance(p.xy()))
    }
}

/// How far forward the nose is, this far from the middle.
fn front(x: f32) -> f32 {
    MID - HALF_LENGTH * round(x / (HALF_WIDTH - 0.05), PLAN)
}

pub fn nose(s: &mut Shapes, holes: &Holes) {
    middle(&mut s.paint, holes);
    grille(s);
    for side in [-1.0, 1.0] {
        lamp(s, Vec3::new(side, 1.0, 1.0));
        // Turn signals, long and flat, under the headlights.
        s.amber.ellipsoid(
            Vec3::new(0.70 * side, 0.497, skin_z(true, 0.70, 0.497)),
            Vec3::new(0.062, 0.018, 0.020),
        );
    }
}

/// The body's skin runs to a point in the very middle of the nose; this sheet lies over that.
fn middle(paint: &mut Shape, holes: &Holes) {
    const SIZE: [usize; 2] = [13, 41];
    let fold = Fold {
        radius: 0.003,
        deep: 0.03,
        steps: 2,
    };
    let at = |r: f32, c: f32| {
        let x = 0.30 * (c / 20.0 - 1.0);
        // It leans back at its edges, into the skin.
        let out = 0.002 - 0.006 * (x / 0.30).powi(4);
        Vec3::new(x, 0.44 + 0.234 * r / 12.0, front(x) - out)
    };
    let inside = Vec3::new(0.0, 0.55, 0.0);
    paint.sheet(&cut(SIZE, inside, Some(fold), at, |p| -holes.distance(p)));
}

/// A way round a box with round corners, seen from the front.
fn around(half: f32, [low, high]: [f32; 2], corner: f32) -> Vec<Vec2> {
    let corners = [
        (half, high, 0.0),
        (-half, high, 0.25),
        (-half, low, 0.5),
        (half, low, 0.75),
    ];
    let mut path: Vec<Vec2> = vec![];
    for (i, (x, y, from)) in corners.into_iter().enumerate() {
        let middle = Vec2::new(
            x - corner * x.signum(),
            if i < 2 { y - corner } else { y + corner },
        );
        for k in 0..=6 {
            let (sin, cos) = (TAU * (from + k as f32 / 24.0)).sin_cos();
            path.push(middle + Vec2::new(cos, sin) * corner);
        }
        // The long sides are bent like the nose.
        if i % 2 == 0 {
            let to = (half - corner) * if i == 0 { -1.0 } else { 1.0 };
            path.extend((1..12).map(|k| Vec2::new(to * (k as f32 / 6.0 - 1.0), y)));
        }
    }
    path.push(path[0]);
    path
}

fn grille(s: &mut Shapes) {
    let (half, high) = GRILLE;
    let surround: Vec<Vec3> = around(half, high, CORNER)
        .into_iter()
        .map(|p| Vec3::new(p.x, p.y, skin_front(p) - 0.003))
        .collect();
    s.chrome.tube(&surround, 0.008, 8);
    // The dark box behind it.
    s.matte.colour = hex(BLACK);
    let path = around(half + 0.004, [high[0] - 0.004, high[1] + 0.004], CORNER);
    let inside = Vec3::new(0.0, 0.6, -3.0);
    s.matte.grid(3, path.len(), inside, |r, c| {
        let p = path[c];
        match r {
            0 => Vec3::new(p.x, p.y, skin_front(p) + 0.002),
            1 => Vec3::new(p.x, p.y, front(p.x) + DEEP),
            _ => Vec3::new(p.x, 0.594, front(p.x) + DEEP),
        }
    });
    let line = |y: f32, half: f32, back: f32| -> Vec<Vec3> {
        (0..=16)
            .map(|i| half * (i as f32 / 8.0 - 1.0))
            .map(|x| Vec3::new(x, y, front(x) + back))
            .collect()
    };
    for i in 0..7 {
        let y = high[0] + (high[1] - high[0]) * (i as f32 + 1.0) / 8.0;
        s.chrome.tube(&line(y, half - 0.004, 0.016), 0.0032, 5);
    }
    for x in [-0.28, -0.14, 0.14, 0.28] {
        let z = front(x) + 0.024;
        let bar = [Vec3::new(x, high[0], z), Vec3::new(x, high[1], z)];
        s.chrome.tube(&bar, 0.0035, 5);
    }
    // Its maker's sign, a pine. There's no such maker.
    let at = |x: f32, y: f32| Vec3::new(x, 0.594 + y, front(0.0) + 0.006);
    s.chrome.tube(&[at(0.0, -0.044), at(0.0, 0.046)], 0.0042, 6);
    for (top, wide) in [(0.040, 0.016), (0.018, 0.026), (-0.006, 0.036)] {
        let branches = [
            at(-wide, top - wide * 0.8),
            at(0.0, top),
            at(wide, top - wide * 0.8),
        ];
        s.chrome.tube(&branches, 0.0048, 6);
    }
}

/// How far forward the skin is at a place on the nose.
fn skin_front(p: Vec2) -> f32 {
    if p.x.abs() < 0.30 {
        front(p.x)
    } else {
        skin_z(true, p.x, p.y)
    }
}

/// A headlight at the bottom of a short, round well in the wing.
fn lamp(s: &mut Shapes, flip: Vec3) {
    let glass = headlight();
    const AROUND: usize = 36;
    let round_it = |c: usize, radius: f32| {
        let (sin, cos) = (TAU * c as f32 / AROUND as f32).sin_cos();
        glass.xy() + Vec2::new(cos, sin) * radius
    };
    let rim = |c: usize| {
        let p = round_it(c, LAMP);
        Vec3::new(p.x, p.y, skin_z(true, p.x, p.y))
    };
    let lens = |c: usize, radius: f32, back: f32| round_it(c, radius).extend(glass.z + back);
    let edge: Vec<Vec3> = (0..=AROUND).map(|c| rim(c) * flip).collect();
    s.chrome.tube(&edge, 0.0055, 8);
    // The well, in the colour of the car.
    let behind = (glass + Vec3::Z * 10.0) * flip;
    s.paint.grid(3, AROUND + 1, behind, |r, c| {
        rim(c).lerp(lens(c, LAMP - 0.008, 0.004), r as f32 / 2.0) * flip
    });
    let ring: Vec<Vec3> = (0..=AROUND)
        .map(|c| lens(c, LAMP - 0.012, 0.0) * flip)
        .collect();
    s.chrome.tube(&ring, 0.0065, 8);
    // Behind the glass: a bowl that shines, for when that's gone.
    s.matte.colour = hex(BLACK);
    s.matte.ellipsoid(
        (glass + Vec3::Z * 0.016) * flip,
        Vec3::new(0.080, 0.080, 0.018),
    );
    s.lens
        .ellipsoid(glass * flip, Vec3::new(0.079, 0.079, 0.020));
}
