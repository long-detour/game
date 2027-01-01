//! What stands along a race track's start and finish straight, a bay at a time.

use super::{
    shape::{Paint, Shape, unit},
    surface::Stuff,
};
use bevy::math::{Vec3, vec3};
use std::f32::consts::TAU;

pub const DARK: Paint = [0.007, 0.008, 0.01];
pub(super) const STEEL: Paint = [0.16, 0.18, 0.2];
pub(super) const PALE: Paint = [0.42, 0.43, 0.44];
pub(super) const CONCRETE: Paint = [0.2, 0.2, 0.195];
pub(super) const GREEN: Paint = [0.012, 0.06, 0.035];
pub(super) const SHADE: Paint = [0.05, 0.055, 0.06];
const GREY: Paint = [0.24, 0.245, 0.25];
/// Thin white cloth: the sky behind it shines through.
const CLOTH: Paint = [0.95, 0.95, 0.95];
const WHITE: Paint = [0.75, 0.75, 0.75];

/// From one pillar to the next, of the stand and of the garages.
pub const BAY: f32 = 8.0;
/// A length of rail and of fence.
pub const LENGTH: f32 = 5.0;

/// How high a rail's three waves are together, and where they end.
pub const WAVES: f32 = 1.08;
pub const TOP: f32 = 1.24;

/// Three waves of steel on posts.
pub fn rail() -> Shape {
    let mut out = Shape::default();
    out.of(Stuff::Rail);
    // From below: a narrow hollow, out to the wide face, and in again, as its picture is shaded.
    const WAVE: [(f32, f32); 5] = [
        (0.0, 0.07),
        (0.17, 0.07),
        (0.38, 0.0),
        (0.83, 0.0),
        (0.96, 0.07),
    ];
    for row in 0..3 {
        for (i, &(y0, x0)) in WAVE.iter().enumerate() {
            let (y1, x1) = WAVE.get(i + 1).copied().unwrap_or((1.0, 0.07));
            let at =
                |x: f32, y: f32, z: f32| vec3(x, TOP - WAVES + (row as f32 + y) * WAVES / 3.0, z);
            out.sheet(
                [
                    at(x0, y0, LENGTH),
                    at(x1, y1, LENGTH),
                    at(x1, y1, 0.0),
                    at(x0, y0, 0.0),
                ],
                STEEL.map(|c| c * 1.25),
            );
        }
    }
    out.of(Stuff::Sheet);
    for z in [0.6, 3.1] {
        out.block(
            vec3(0.08, 0.0, z),
            vec3(0.2, 1.3, z + 0.1),
            STEEL.map(|c| c * 0.6),
        );
    }
    out
}

/// The posts and wires that keep a wheel out of the stand. It leans over the track at the top.
pub fn fence() -> Shape {
    let mut out = Shape::default();
    out.of(Stuff::Sheet);
    let (knee, top) = (vec3(0.0, 2.9, 0.0), vec3(-0.55, 3.5, 0.0));
    let post = STEEL.map(|c| c * 0.5);
    for z in [0.0, LENGTH * 0.5] {
        out.beam(Vec3::Z * z, knee + Vec3::Z * z, 0.1, post);
        out.beam(knee + Vec3::Z * z, top + Vec3::Z * z, 0.08, post);
    }
    for i in 0..4 {
        let y = 0.5 + i as f32 * 0.8;
        out.beam(vec3(0.0, y, 0.0), vec3(0.0, y, LENGTH), 0.022, STEEL);
    }
    out.beam(top, top + Vec3::Z * LENGTH, 0.03, STEEL);
    out
}

/// The woven wire between the fence's posts.
pub fn net() -> Shape {
    let mut out = Shape::default();
    let (low, knee, top) = (Vec3::Y * 0.2, vec3(0.0, 2.9, 0.0), vec3(-0.55, 3.5, 0.0));
    let along = Vec3::Z * LENGTH;
    out.of(Stuff::Net);
    for (a, b) in [(low, knee), (knee, top)] {
        out.face([a, a + along, b + along, b], STEEL);
    }
    out
}

/// How deep and how high the garages are.
pub const DEEP: f32 = 12.0;
pub const TALL: f32 = 8.6;

/// A garage of the pits with its door, a floor of windows over it, and a lit edge under the roof.
pub fn garage(number: u32) -> Shape {
    let mut out = Shape::default();
    out.of(Stuff::Sheet);
    out.of(Stuff::Concrete)
        .block(vec3(0.0, 0.0, 0.0), vec3(DEEP, TALL, BAY), GREY);
    let front = |out: &mut Shape, x: f32, (y0, y1): (f32, f32), (z0, z1): (f32, f32), paint| {
        out.block(vec3(-x, y0, z0), vec3(0.0, y1, z1), paint);
    };
    let open = unit(number, 3) < 0.3;
    out.of(Stuff::Shutter);
    front(
        &mut out,
        0.02,
        (0.0, 3.3),
        (1.0, 7.0),
        if open { DARK } else { [0.2, 0.21, 0.22] },
    );
    out.of(Stuff::Concrete);
    front(&mut out, 0.3, (0.0, 3.6), (-0.3, 0.3), GREY);
    // Over the doors a dark band, then glass behind a balcony, and names under the roof.
    out.of(Stuff::Sheet);
    front(&mut out, 0.5, (3.6, 4.5), (0.0, BAY), DARK);
    if unit(number, 5) < 0.6 {
        let at = |y: f32, z: f32| vec3(-0.06, y, z);
        let name = (unit(number, 6) * 7.99) as u32;
        out.board(
            [at(7.3, 1.6), at(7.3, 6.4), at(8.5, 6.4), at(8.5, 1.6)],
            name,
            0.9,
        );
    }
    out.of(Stuff::Glass);
    front(&mut out, 0.02, (5.2, 7.2), (0.2, 7.8), [0.02, 0.028, 0.035]);
    out.of(Stuff::Sheet);
    for z in [2.0, 4.0, 6.0] {
        front(&mut out, 0.05, (5.2, 7.2), (z - 0.04, z + 0.04), STEEL);
    }
    front(&mut out, 1.6, (4.5, 4.7), (0.0, BAY), CONCRETE);
    for y in [5.1, 5.45, 5.8] {
        out.beam(vec3(-1.55, y, 0.0), vec3(-1.55, y, BAY), 0.04, STEEL);
    }
    out.beam(vec3(-1.55, 4.7, 0.1), vec3(-1.55, 5.8, 0.1), 0.05, STEEL);
    front(&mut out, 2.2, (TALL, TALL + 0.35), (0.0, BAY), SHADE);
    out.of(Stuff::Lamp);
    front(
        &mut out,
        2.25,
        (TALL + 0.05, TALL + 0.3),
        (0.0, BAY),
        [8.0, 8.0, 7.8],
    );
    out
}

/// The pits' ground, from the track's edge under the wall to the garages, and a line a car stays behind.
pub fn pit_lane() -> Shape {
    let mut out = Shape::default();
    let mut slab = |x0: f32, x1: f32, y: f32, paint: Paint| {
        let at = |x: f32, z: f32| vec3(x, y, z);
        out.face([at(x0, 0.0), at(x0, BAY), at(x1, BAY), at(x1, 0.0)], paint);
    };
    // In strips, as it's darker under the wall and the balcony.
    for two in [-2.55, -1.0, -0.1, 0.5, 2.0, 5.0, 9.0, 11.0, 12.2, 13.2].windows(2) {
        slab(two[0], two[1], 0.03, CONCRETE.map(|c| c * 0.55));
    }
    slab(7.0, 7.15, 0.035, WHITE);
    out
}

/// The wall between the pits and the track, and on it the dark screens people stand behind.
pub fn pit_wall(number: u32) -> Shape {
    let mut out = Shape::default();
    out.of(Stuff::Sheet);
    out.block(Vec3::ZERO, vec3(0.35, 1.25, BAY), [0.006, 0.007, 0.01]);
    out.block(vec3(-0.02, 1.25, 0.0), vec3(0.37, 1.31, BAY), SHADE);
    let at = |y: f32, z: f32| vec3(-0.03, y, z);
    let low = [at(0.15, 2.0), at(0.15, 6.0), at(1.15, 6.0), at(1.15, 2.0)];
    out.board(low, number / 2 % 8, 0.9);
    let (z0, z1) = (1.1, 6.9);
    out.block(vec3(0.1, 1.3, z0), vec3(0.16, 4.1, z1), DARK);
    // A net of wires before it, and a brim against the rain.
    let wire = [0.09, 0.105, 0.12];
    for i in 0..=20 {
        let z = z0 + (z1 - z0) * i as f32 / 20.0;
        out.face(
            [
                vec3(0.09, 1.3, z - 0.02),
                vec3(0.09, 1.3, z + 0.02),
                vec3(0.09, 4.1, z + 0.02),
                vec3(0.09, 4.1, z - 0.02),
            ],
            wire,
        );
    }
    for i in 0..=10 {
        let y = 1.3 + 0.28 * i as f32;
        out.face(
            [
                vec3(0.085, y - 0.02, z0),
                vec3(0.085, y - 0.02, z1),
                vec3(0.085, y + 0.02, z1),
                vec3(0.085, y + 0.02, z0),
            ],
            wire,
        );
    }
    out.sheet(
        [
            vec3(-0.5, 4.45, z0),
            vec3(-0.5, 4.45, z1),
            vec3(0.16, 4.1, z1),
            vec3(0.16, 4.1, z0),
        ],
        DARK,
    );
    for i in 0..=20 {
        let z = z0 + (z1 - z0) * i as f32 / 20.0;
        out.beam(vec3(-0.5, 4.44, z), vec3(0.14, 4.09, z), 0.03, wire);
    }
    for t in [0.0, 0.5] {
        let at = vec3(-0.5, 4.44, z0).lerp(vec3(0.14, 4.09, z0), t);
        out.beam(at, at + Vec3::Z * (z1 - z0), 0.04, wire);
    }
    for z in [z0, z1] {
        out.beam(vec3(0.13, 1.2, z), vec3(0.13, 4.2, z), 0.1, STEEL);
    }
    out
}

/// Over the start: two towers, a girder from one to the other, a chequered band and the lamps.
/// `across` metres from tower to tower; x = 0 is the left one's place when it stands on the right.
pub fn gantry(across: f32) -> Shape {
    const FOOT: f32 = 7.2;
    const HIGH: f32 = 9.2;
    let mut out = Shape::default();
    out.of(Stuff::Sheet);
    let navy = [0.005, 0.009, 0.022];
    for x in [0.0, -across] {
        out.block(
            vec3(x - 0.6, 0.0, -0.6),
            vec3(x + 0.6, HIGH + 0.3, 0.6),
            navy,
        );
    }
    for (y, z) in [
        (FOOT + 1.0, -0.5),
        (FOOT + 1.0, 0.5),
        (HIGH, -0.5),
        (HIGH, 0.5),
    ] {
        out.beam(vec3(0.0, y, z), vec3(-across, y, z), 0.14, navy);
    }
    let bays = (across / 1.2).round();
    for i in 0..bays as u32 {
        let (a, b) = (-across * i as f32 / bays, -across * (i as f32 + 1.0) / bays);
        let (low, high) = if i % 2 == 0 {
            (FOOT + 1.0, HIGH)
        } else {
            (HIGH, FOOT + 1.0)
        };
        for z in [-0.5, 0.5] {
            out.beam(vec3(a, low, z), vec3(b, high, z), 0.07, navy);
        }
    }
    let squares = (across - 2.0) / 0.5;
    for i in 0..squares as u32 {
        for j in 0..2 {
            let (x, y) = (-1.0 - i as f32 * 0.5, FOOT + 0.45 - j as f32 * 0.5);
            let paint = if (i + j) % 2 == 0 { CLOTH } else { DARK };
            out.block(vec3(x - 0.5, y, -0.62), vec3(x, y + 0.5, -0.58), paint);
        }
    }
    let middle = -across * 0.5;
    out.block(
        vec3(middle - 3.3, FOOT - 1.0, -0.6),
        vec3(middle + 3.3, FOOT - 0.1, -0.4),
        DARK,
    );
    out.of(Stuff::Lamp);
    for i in 0..8 {
        let centre = vec3(middle - 2.8 + i as f32 * 0.8, FOOT - 0.55, -0.62);
        disc(&mut out, centre, 0.29, [5.0, 0.35, 0.25]);
    }
    out
}

/// A round plate that looks back at whoever comes.
fn disc(out: &mut Shape, centre: Vec3, radius: f32, paint: Paint) {
    let rim = |i: u32| {
        let turn = i as f32 / 12.0 * TAU;
        centre + vec3(turn.cos(), turn.sin(), 0.0) * radius
    };
    for i in (0..12).step_by(2) {
        out.face([centre, rim(i + 2), rim(i + 1), rim(i)], paint);
    }
}

/// Little flags on a line between two poles, across the track.
pub fn flags(across: f32) -> Shape {
    const HIGH: f32 = 8.6;
    let mut out = Shape::default();
    out.of(Stuff::Sheet);
    for x in [0.0, -across] {
        out.beam(Vec3::X * x, vec3(x, HIGH + 0.4, 0.0), 0.12, STEEL);
    }
    let many = (across / 0.9) as u32;
    let hang = |i: u32| {
        let t = i as f32 / many as f32;
        vec3(-across * t, HIGH - 1.1 * 4.0 * t * (1.0 - t), 0.0)
    };
    const COLOURS: [Paint; 4] = [
        [0.45, 0.03, 0.02],
        [0.5, 0.36, 0.02],
        [0.02, 0.06, 0.3],
        [0.02, 0.02, 0.025],
    ];
    for i in 0..many {
        let (a, b) = (hang(i), hang(i + 1));
        out.beam(a, b, 0.02, DARK);
        let (a, b) = (a.lerp(b, 0.1), a.lerp(b, 0.9));
        let tip = (a + b) * 0.5 - vec3(0.0, 1.0, 0.15);
        out.sheet([a, tip, tip, b], COLOURS[i as usize % 4]);
    }
    out
}

/// The round tower where the pits end: floors of glass between pale rings.
pub fn tower() -> Shape {
    const SIDES: u32 = 28;
    let mut out = Shape::default();
    out.of(Stuff::Sheet);
    let middle = vec3(11.0, 0.0, 11.0);
    let mut ring = |stuff: Stuff, radius: f32, (low, high): (f32, f32), paint: Paint| {
        out.of(stuff);
        let rim = |i: u32| {
            let turn = i as f32 / SIDES as f32 * TAU;
            middle + vec3(turn.cos(), 0.0, turn.sin()) * radius
        };
        let (low, high) = (Vec3::Y * low, Vec3::Y * high);
        for i in 0..SIDES {
            let (a, b) = (rim(i), rim(i + 1));
            out.face([b + low, a + low, a + high, b + high], paint);
            let centre = middle + high;
            out.face([centre, b + high, a + high, centre], paint);
            out.face([middle + low, a + low, b + low, middle + low], SHADE);
        }
    };
    ring(Stuff::Glass, 7.5, (0.0, 15.0), [0.02, 0.028, 0.035]);
    for floor in 0..4 {
        let y = 3.4 + floor as f32 * 3.6;
        ring(
            Stuff::Concrete,
            9.0 + floor as f32 * 0.5,
            (y, y + 1.1),
            PALE,
        );
        ring(
            Stuff::Lamp,
            9.05 + floor as f32 * 0.5,
            (y + 0.45, y + 0.6),
            [2.2, 2.2, 2.1],
        );
    }
    ring(Stuff::Concrete, 11.5, (15.2, 15.7), PALE);
    out
}
