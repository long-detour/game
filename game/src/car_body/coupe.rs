//! The coupe, put together from its skin. No real make.

use super::{
    ARCH, FRONT, HALF_BASE, HALF_LENGTH, MID, REAR,
    cabin::{self, LINING, Light},
    doors::{self, Cutout, Door, Piece},
    ends,
    shape::{Shape, cloth, hex, round},
    skin::*,
    under::under,
};
use bevy::prelude::*;
use car::WHEEL_RADIUS;
use std::f32::consts::{PI, TAU};

/// Which of the windows is `quarter`, and which are in the doors, left and right.
const QUARTER: usize = 4;
const DOORS: [usize; 2] = [5, 1];

/// The windows: where round the cabin, and how high.
const WINDOWS: [([f32; 2], [f32; 2]); 6] = [
    ([-0.93, 0.93], [0.07, 0.95]),
    ([1.12, 2.04], [0.10, 0.93]),
    ([2.12, 2.72], [0.10, 0.93]),
    ([3.10, 4.90], [0.09, 0.93]),
    ([5.28, 5.88], [0.10, 0.93]),
    ([5.96, 6.88], [0.10, 0.93]),
];

#[derive(Default, Clone)]
pub struct Shapes {
    pub paint: Shape,
    pub chrome: Shape,
    pub matte: Shape,
    /// What's within, of the same stuff as `matte`. It throws no shadow.
    pub cabin: Shape,
    pub glass: Shape,
    pub tail: Shape,
    pub bulbs: Shape,
    /// The hazard lights, see hazard.rs.
    pub amber: Shape,
    pub lens: Shape,
    /// The second colour of a camper.
    pub cream: Shape,
    /// The steering wheel, of those that nobody looks out of.
    pub wheel: Shape,
    /// The rear window on the left, which goes down for the dog in yours.
    pub quarter: Shape,
    /// Front and rear, each around its own middle, [`BUMPERS`].
    pub bumpers: [Shape; 2],
    /// Left and right. The rest has a hole for them.
    pub doors: [Door; 2],
}

impl Shapes {
    /// All that's drawn as matte.
    pub fn dull(&self) -> Shape {
        let mut all = self.matte.clone();
        all.join(&self.cabin);
        all
    }

    /// The same with its doors shut, as one piece.
    pub fn shut(&self) -> Shapes {
        let mut all = self.clone();
        for door in std::mem::take(&mut all.doors) {
            all.paint.join(&door.paint);
            all.matte.join(&door.matte);
            all.chrome.join(&door.chrome);
            all.glass.join(&door.glass);
        }
        all
    }
}

pub const BUMPERS: [Vec3; 2] = [
    Vec3::new(0.0, 0.425, FRONT - 0.045),
    Vec3::new(0.0, 0.445, REAR + 0.045),
];

pub const BLACK: u32 = 0x0a0a0b;
pub const SEAM: u32 = 0x040607;
pub const SEAT: u32 = 0x3a2418;

/// The body faces away from here.
const CENTRE: Vec3 = Vec3::new(0.0, 0.55, 0.0);

pub fn build() -> Shapes {
    let mut s = Shapes::default();

    let zs = stations();
    // The skin from the sill to the middle, in one go so that the light runs over it unbroken.
    const FLANK: usize = 9;
    const DECK: usize = 32;
    let rows = FLANK + DECK + 1;
    let skin = |row: f32, col: f32| {
        let i = (col.max(0.0) as usize).min(zs.len() - 2);
        let z = zs[i] + (zs[i + 1] - zs[i]) * (col - i as f32).clamp(0.0, 1.0);
        if row <= FLANK as f32 {
            let low = lower_edge(z).min(shoulder(z));
            flank(z, low + (shoulder(z) - low) * row.max(0.0) / FLANK as f32)
        } else {
            deck(z, ((row - FLANK as f32) / DECK as f32).min(1.0))
        }
    };
    let cutout = Cutout::new();
    let side = cutout.body([rows, zs.len()], CENTRE, skin);
    for mirror in [1.0, -1.0] {
        let flip = Vec3::new(mirror, 1.0, 1.0);
        s.paint.sheet(&if mirror > 0.0 {
            side.clone()
        } else {
            side.clone().mirrored()
        });
        arches(&mut s.matte, flip);
        // The sill's black lower edge, between the wheels.
        s.matte.grid(2, 12, CENTRE, |r, c| {
            let z = -0.90 + 1.80 * c as f32 / 11.0;
            let y = 0.235 + 0.05 * r as f32;
            (flank(z, y) + Vec3::X * 0.004) * flip
        });
    }
    // The skin runs to a point in the very middle of the nose and the tail; this closes it.
    for z in [FRONT + 0.012, REAR - 0.012] {
        s.paint
            .cuboid(Vec3::new(0.0, 0.575, z), Vec3::new(0.36, 0.23, 0.022));
    }
    underside(&mut s.matte);
    under(&mut s.matte, Vec3::new(-0.48, 0.285, 1.80));
    cabin_walls(&mut s, &cutout);
    for side in [1.0, -1.0] {
        details(&mut s, Vec3::new(side, 1.0, 1.0));
    }
    inside(&mut s);
    ends::ends(&mut s);
    s
}

/// Where along the car its skin has corners: even steps, closer round the arches and at both ends.
fn stations() -> Vec<f32> {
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
    zs.extend([MID - HALF_LENGTH * 0.935, MID + HALF_LENGTH * 0.935]);
    zs.sort_by(f32::total_cmp);
    zs.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    zs
}

/// Into the wheel arch, and the black inside it.
fn arches(matte: &mut Shape, flip: Vec3) {
    for axle in [-HALF_BASE, HALF_BASE] {
        let edge = |c: usize| {
            let (sin, cos) = (PI * c as f32 / 24.0).sin_cos();
            flank(axle - ARCH * cos, WHEEL_RADIUS - 0.06 + (ARCH + 0.06) * sin)
        };
        matte.colour = hex(BLACK);
        matte.grid(2, 25, Vec3::new(0.0, 2.0, axle), |r, c| {
            let mut at = edge(c);
            at.x = if r == 0 { at.x - 0.004 } else { 0.48 };
            at * flip
        });
    }
}

fn underside(matte: &mut Shape) {
    // The underside, and what fills the arches.
    matte.colour = hex(BLACK);
    // Before the cabin and behind it. It has walls and a floor of its own.
    for (from, to) in [(-1.65, -0.93), (1.42, 1.65)] {
        let (middle, long) = ((from + to) / 2.0, to - from);
        matte.cuboid(Vec3::new(0.0, 0.50, middle), Vec3::new(0.96, 0.46, long));
    }
    matte.cuboid(Vec3::new(0.0, 0.257, 0.0), Vec3::new(1.56, 0.034, 1.85));
}

/// The cabin's walls face away from here.
const CABIN: Vec3 = Vec3::new(0.0, 0.9, 0.38);
/// Between the roof and its lining.
const THICK: f32 = 0.018;

fn patch(shape: &mut Shape, p: [f32; 2], t: [f32; 2], push: f32) {
    let steps = (((p[1] - p[0]) * 14.0) as usize).max(2);
    shape.grid(9, steps + 1, CABIN, |r, c| {
        let p = p[0] + (p[1] - p[0]) * c as f32 / steps as f32;
        let t = t[0] + (t[1] - t[0]) * r as f32 / 8.0;
        let at = cabin(p, t);
        at + (at - Vec3::new(0.0, at.y, 0.38)).normalize() * push
    });
}

/// All of the cabin's wall between the windows, with holes for the doors, and the roof.
fn walls(s: &mut Shapes, cutout: &Cutout) {
    // The left half is the right one's mirror image: from the middle of the windscreen to that of
    // the rear window.
    let mut half = Shape::default();
    // And what one sees of it from inside.
    let mut lining = Shape {
        colour: cloth(LINING),
        ..default()
    };
    let mut from = 0.0;
    for (p, t) in &WINDOWS[..4] {
        let p = [p[0].max(0.0), p[1].min(4.0)];
        let all = Piece {
            p: [from, p[1]],
            t: [0.0, 1.0],
        };
        for piece in all.without(Piece { p, t: *t }) {
            if piece.p[1] > piece.p[0] {
                let wall = cutout.wall(piece);
                half.sheet(&wall);
                lining.sheet(&wall.inner(THICK));
            }
        }
        from = p[1];
    }
    s.paint.join(&half);
    s.paint.join(&half.mirrored());
    s.cabin.join(&lining);
    s.cabin.join(&lining.mirrored());
    let mut seal = Shape::default();
    cutout.seal(&mut seal);
    s.matte.join(&seal);
    s.matte.join(&seal.mirrored());
    let top = |r: usize, c: usize| roof(8.0 * c as f32 / 96.0, r as f32 / 12.0);
    s.paint.grid(13, 97, CABIN, top);
    s.cabin.colour = cloth(LINING);
    s.cabin.grid(7, 49, Vec3::Y * 3.0, |r, c| {
        top(2 * r, 2 * c) - Vec3::Y * THICK
    });
}

fn cabin_walls(s: &mut Shapes, cutout: &Cutout) {
    walls(s, cutout);
    let (p, t) = WINDOWS[DOORS[1]];
    let door = doors::right(cutout, Piece { p, t });
    s.doors = [door.mirrored(), door];
    for (i, (p, t)) in WINDOWS.into_iter().enumerate() {
        let door = DOORS.iter().position(|&window| window == i);
        let (glass, chrome) = match door {
            Some(door) => {
                let door = &mut s.doors[door];
                (&mut door.glass, &mut door.chrome)
            }
            None if i == QUARTER => (&mut s.quarter, &mut s.chrome),
            None => (&mut s.glass, &mut s.chrome),
        };
        let first = glass.positions.len();
        patch(glass, p, t, -0.006);
        glass.pane(first);

        // A chrome edge.
        let mut path = Vec::new();
        for i in 0..80 {
            let k = i as f32 / 20.0;
            let (a, b) = match i / 20 {
                0 => (k, 0.0),
                1 => (1.0, k - 1.0),
                2 => (3.0 - k, 1.0),
                _ => (0.0, 4.0 - k),
            };
            path.push(cabin(p[0] + (p[1] - p[0]) * a, t[0] + (t[1] - t[0]) * b));
        }
        path.push(path[0]);
        chrome.tube(&path, 0.009, 6);
    }
}

/// Seams, handles, mirrors: what tells you how big the car is.
fn details(s: &mut Shapes, flip: Vec3) {
    s.matte.colour = hex(SEAM);
    let line = |from: f32, to: f32, at: &dyn Fn(f32) -> Vec3| -> Vec<Vec3> {
        (0..=24)
            .map(|i| at(from + (to - from) * i as f32 / 24.0) * flip)
            .collect()
    };
    // Bonnet and boot lid.
    for (from, to) in [(-0.66, -1.86), (1.46, 1.98)] {
        s.matte
            .tube(&line(from, to, &|z| deck_at(z, 0.60)), 0.0035, 4);
        s.matte
            .tube(&line(0.0, 0.60, &|x| deck_at(to, x)), 0.0035, 4);
    }
    // A thin chrome line along the flank.
    let strip = |z: f32| flank(z, 0.655) + Vec3::X * 0.002;
    let door = &mut s.doors[usize::from(flip.x > 0.0)].chrome;
    let ends = [doors::FRONT_EDGE, doors::REAR_EDGE];
    s.chrome
        .tube(&line(-0.86, ends[0] - 0.006, &strip), 0.007, 6);
    door.tube(&line(ends[0] + 0.002, ends[1] - 0.002, &strip), 0.007, 6);
    s.chrome
        .tube(&line(ends[1] + 0.006, 0.86, &strip), 0.007, 6);
    // The mirror.
    let foot = deck_at(-0.42, 0.745);
    door.tube(
        &[foot * flip, (foot + Vec3::new(0.075, 0.085, 0.0)) * flip],
        0.008,
        6,
    );
    door.ellipsoid(
        (foot + Vec3::new(0.095, 0.115, 0.0)) * flip,
        Vec3::new(0.072, 0.045, 0.034),
    );
}

fn inside(s: &mut Shapes) {
    cabin::furnish(&mut s.cabin, &mut s.paint);
    let light = Light::through(&WINDOWS);
    light.falls_on(&mut s.cabin, 0);
    for door in &mut s.doors {
        light.falls_on(&mut door.matte, 0);
    }
    // On the left, as where the traffic keeps right.
    let ring: Vec<Vec3> = (0..=24)
        .map(|i| {
            let (sin, cos) = (TAU * i as f32 / 24.0).sin_cos();
            Vec3::new(-0.33 + 0.18 * cos, 0.93 + 0.165 * sin, -0.12 - 0.06 * sin)
        })
        .collect();
    s.wheel.colour = hex(BLACK);
    s.wheel.tube(&ring, 0.013, 6);
    let middle = cabin::MIRROR - cabin::mirror_looks() * Vec3::Z;
    s.chrome.grid(2, 41, middle, |r, c| {
        cabin::mirror_at(TAU * c as f32 / 40.0, 0.97 * r as f32, 0.002)
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_has_no_more_corners_than_one_sees() {
        let shut = build().shut();
        let parts = [&shut.paint, &shut.matte, &shut.chrome, &shut.glass];
        let count = parts.map(|shape| shape.indices.len() / 3);
        println!("paint, matte, chrome, glass: {count:?} triangles");
        // Four times in a frame: in the picture and in three maps of the shadows.
        assert!(count.iter().sum::<usize>() < 60_000);
    }

    #[test]
    fn zz_count() {
        let s = build();
        for (n, x) in [
            ("cabin", &s.cabin),
            ("matte", &s.matte),
            ("paint", &s.paint),
            ("door matte", &s.doors[0].matte),
        ] {
            println!(
                "{n} {} theirs {}",
                x.indices.len() / 3,
                x.simpler(0.09).indices.len() / 3
            );
        }
        let mut c = Shape::default();
        crate::car_body::cabin::furnish(&mut c, &mut Shape::default());
        println!("furnish {}", c.indices.len() / 3);
    }

    #[test]
    fn every_window_knows_which_it_is() {
        let all = build().shut();
        let mut glass = all.glass;
        glass.join(&all.quarter);
        let mut panes = glass.colours.clone();
        panes.dedup();
        assert_eq!(panes.len(), WINDOWS.len());
        let side = |pane: &&[f32; 4]| pane[2] > 0.5;
        assert_eq!(panes.iter().filter(side).count(), 4);
        // The windscreen, in the middle and at the front.
        assert!(
            panes[0][0].abs() < 0.01 && panes[0][3] < 0.0,
            "{:?}",
            panes[0]
        );
    }
}
