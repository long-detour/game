//! What stands along a race track's start and finish straight, a bay at a time.

use super::shape::{Paint, Shape, unit};
use bevy::math::{Vec3, vec3};
use std::f32::consts::TAU;

pub const DARK: Paint = [0.012, 0.014, 0.017];
const STEEL: Paint = [0.16, 0.18, 0.2];
const PALE: Paint = [0.42, 0.43, 0.44];
const CONCRETE: Paint = [0.2, 0.2, 0.195];
const GREEN: Paint = [0.012, 0.06, 0.035];
const SHADE: Paint = [0.05, 0.055, 0.06];
const WHITE: Paint = [0.75, 0.75, 0.75];

/// From one pillar to the next, of the stand and of the garages.
pub const BAY: f32 = 8.0;
/// A length of rail and of fence.
pub const LENGTH: f32 = 5.0;

/// Three waves of steel on posts.
pub fn rail() -> Shape {
    let mut out = Shape::default();
    for row in 0..3 {
        // Each wave is pushed in and out like a W lying on its side.
        let foot = 0.16 + row as f32 * 0.36;
        let wave = [
            (0.0, 0.07),
            (0.07, 0.0),
            (0.13, 0.0),
            (0.17, 0.06),
            (0.21, 0.0),
            (0.27, 0.0),
            (0.33, 0.07),
        ];
        for (i, two) in wave.windows(2).enumerate() {
            let [(y0, x0), (y1, x1)] = [two[0], two[1]];
            let paint = STEEL.map(|c| c * [0.75, 1.0, 1.25, 0.7, 1.0, 1.3][i]);
            let at = |x: f32, y: f32, z: f32| vec3(x, foot + y, z);
            out.sheet(
                [
                    at(x0, y0, LENGTH),
                    at(x1, y1, LENGTH),
                    at(x1, y1, 0.0),
                    at(x0, y0, 0.0),
                ],
                paint,
            );
        }
    }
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
    let (knee, top) = (vec3(0.0, 2.9, 0.0), vec3(-0.55, 3.5, 0.0));
    let post = STEEL.map(|c| c * 0.5);
    for z in [0.0, LENGTH * 0.5] {
        out.beam(Vec3::Z * z, knee + Vec3::Z * z, 0.1, post);
        out.beam(knee + Vec3::Z * z, top + Vec3::Z * z, 0.08, post);
    }
    for i in 0..9 {
        let y = 0.35 + i as f32 * 0.32;
        out.beam(vec3(0.0, y, 0.0), vec3(0.0, y, LENGTH), 0.022, STEEL);
    }
    out.beam(top, top + Vec3::Z * LENGTH, 0.03, STEEL);
    out
}

/// A roofed stand, 8 m of it: steps with seats and people, `deep` rows, under a roof on girders.
/// `seats` is the colour of the empty ones; `number` tells one bay from the next.
pub fn stand(rows: u32, seats: Paint, number: u32) -> Shape {
    const RISE: f32 = 0.46;
    const DEPTH: f32 = 0.82;
    let mut out = Shape::default();
    let front = 2.3;
    out.block(vec3(0.0, 0.0, 0.0), vec3(0.25, front + 0.9, BAY), CONCRETE);
    // A dark band for the boards, and a pale edge over it.
    out.block(vec3(-0.06, 1.2, 0.05), vec3(0.0, 2.5, BAY - 0.05), GREEN);
    for row in 0..rows {
        let (x, y) = (0.6 + row as f32 * DEPTH, front + row as f32 * RISE);
        let tone = CONCRETE.map(|c| c * (0.95 - 0.5 * row as f32 / rows as f32));
        out.face(
            [
                vec3(x, y - RISE, 0.0),
                vec3(x, y - RISE, BAY),
                vec3(x, y, BAY),
                vec3(x, y, 0.0),
            ],
            tone,
        );
        out.face(
            [
                vec3(x, y, 0.0),
                vec3(x, y, BAY),
                vec3(x + DEPTH, y, BAY),
                vec3(x + DEPTH, y, 0.0),
            ],
            tone,
        );
        for seat in 0..13 {
            let z = 0.75 + seat as f32 * 0.54;
            let luck = |k: u32| unit(number * 977 + row * 31 + seat, k);
            sit(&mut out, vec3(x + 0.42, y, z), luck(1) < 0.55, seats, luck);
        }
    }
    let (back, high) = (0.6 + rows as f32 * DEPTH, front + rows as f32 * RISE);
    let wall = high + 4.6;
    out.sheet(
        [
            vec3(back, 0.0, 0.0),
            vec3(back, 0.0, BAY),
            vec3(back, wall, BAY),
            vec3(back, wall, 0.0),
        ],
        SHADE,
    );
    // The roof rises towards the track, so that everybody sees it.
    let (low, lip) = (vec3(back + 0.5, wall, 0.0), vec3(-1.5, wall + 2.2, 0.0));
    let along = Vec3::Z * BAY;
    out.face([low, lip, lip + along, low + along], SHADE);
    let up = Vec3::Y * 0.3;
    out.face(
        [low + up + along, lip + up + along, lip + up, low + up],
        PALE,
    );
    out.block(
        lip - vec3(0.15, 0.25, 0.0),
        lip + vec3(0.1, 0.45, BAY),
        PALE,
    );
    // A wide girder a bay, deep at the back and thin at the edge, and purlins from one to the next.
    let (girder, thick) = ([0.1, 0.135, 0.13], Vec3::Z * 0.34);
    let under = [low - Vec3::Y * 1.5, lip - Vec3::Y * 0.35];
    out.face([under[0], under[1], lip, low], girder);
    out.face(
        [low + thick, lip + thick, under[1] + thick, under[0] + thick],
        girder,
    );
    out.face(
        [under[0], under[0] + thick, under[1] + thick, under[1]],
        girder.map(|c| c * 1.3),
    );
    for i in 1..9 {
        let at = low.lerp(lip, i as f32 / 9.0) - Vec3::Y * 0.12;
        out.beam(at, at + along, 0.16, [0.2, 0.22, 0.22]);
    }
    out.block(
        vec3(back - 0.5, 0.0, 0.0),
        vec3(back - 0.1, wall, 0.4),
        STEEL,
    );
    out
}

/// A seat, empty or with somebody in it: a body, a head, and nothing one can't see from the track.
fn sit(out: &mut Shape, at: Vec3, taken: bool, seats: Paint, luck: impl Fn(u32) -> f32) {
    let wide = Vec3::Z * 0.21;
    let back = at + vec3(0.2, 0.0, 0.0);
    if !taken {
        let high = Vec3::Y * 0.42;
        out.face(
            [
                back - wide,
                back + wide,
                back + wide + high,
                back - wide + high,
            ],
            seats,
        );
        return;
    }
    const COATS: [Paint; 7] = [
        [0.3, 0.03, 0.025],
        [0.03, 0.07, 0.22],
        [0.4, 0.4, 0.38],
        [0.02, 0.02, 0.025],
        [0.42, 0.28, 0.03],
        [0.05, 0.16, 0.1],
        [0.12, 0.13, 0.15],
    ];
    let coat = COATS[(luck(2) * 6.99) as usize].map(|c| c * (0.6 + 0.6 * luck(3)));
    let (foot, tall) = (at - Vec3::X * 0.1, 0.62 + 0.14 * luck(4));
    let (chest, lean) = (Vec3::Y * tall, Vec3::X * 0.12);
    let wide = wide * (0.9 + 0.2 * luck(5));
    out.face(
        [
            foot - wide,
            foot + wide,
            foot + wide + chest + lean,
            foot - wide + chest + lean,
        ],
        coat,
    );
    let head = foot + chest + lean + Vec3::Y * 0.02;
    let (half, high) = (Vec3::Z * 0.085, Vec3::Y * 0.23);
    let skin = [0.34, 0.19, 0.12].map(|c: f32| c * (0.45 + 0.75 * luck(6)));
    out.face(
        [
            head - half,
            head + half,
            head + half + high,
            head - half + high,
        ],
        skin,
    );
}

/// A garage of the pits with its door, a floor of windows over it, and a lit edge under the roof.
pub fn garage(number: u32) -> Shape {
    const DEEP: f32 = 12.0;
    const TALL: f32 = 8.6;
    let mut out = Shape::default();
    out.block(vec3(0.0, 0.0, 0.0), vec3(DEEP, TALL, BAY), PALE);
    let front = |out: &mut Shape, x: f32, (y0, y1): (f32, f32), (z0, z1): (f32, f32), paint| {
        out.block(vec3(-x, y0, z0), vec3(0.0, y1, z1), paint);
    };
    let open = unit(number, 3) < 0.3;
    front(
        &mut out,
        0.02,
        (0.0, 3.3),
        (1.0, 7.0),
        if open { DARK } else { [0.06, 0.065, 0.07] },
    );
    if !open {
        for i in 1..8 {
            front(
                &mut out,
                0.05,
                (i as f32 * 0.4, i as f32 * 0.4 + 0.04),
                (1.0, 7.0),
                DARK,
            );
        }
    }
    front(&mut out, 0.3, (0.0, 3.6), (-0.3, 0.3), PALE);
    // Over the doors a dark band for names, then glass behind a balcony.
    front(&mut out, 0.5, (3.6, 4.5), (0.0, BAY), DARK);
    front(&mut out, 0.02, (5.2, 7.2), (0.2, 7.8), [0.02, 0.028, 0.035]);
    for z in [2.0, 4.0, 6.0] {
        front(&mut out, 0.05, (5.2, 7.2), (z - 0.04, z + 0.04), STEEL);
    }
    front(&mut out, 1.6, (4.5, 4.7), (0.0, BAY), CONCRETE);
    for y in [5.1, 5.45, 5.8] {
        out.beam(vec3(-1.55, y, 0.0), vec3(-1.55, y, BAY), 0.04, STEEL);
    }
    out.beam(vec3(-1.55, 4.7, 0.1), vec3(-1.55, 5.8, 0.1), 0.05, STEEL);
    front(&mut out, 2.2, (TALL, TALL + 0.35), (0.0, BAY), PALE);
    front(
        &mut out,
        2.25,
        (TALL + 0.1, TALL + 0.2),
        (0.0, BAY),
        [3.0, 3.0, 2.9],
    );
    out
}

/// The wall between the pits and the track, and on it the dark screens people stand behind.
pub fn pit_wall() -> Shape {
    let mut out = Shape::default();
    out.block(Vec3::ZERO, vec3(0.35, 1.25, BAY), [0.012, 0.014, 0.02]);
    out.block(vec3(-0.02, 1.25, 0.0), vec3(0.37, 1.31, BAY), SHADE);
    let (z0, z1) = (1.1, 6.9);
    out.block(vec3(0.1, 1.3, z0), vec3(0.16, 4.1, z1), DARK);
    // A net of wires before it, and a brim against the rain.
    let wire = [0.05, 0.055, 0.06];
    for i in 0..=14 {
        let z = z0 + (z1 - z0) * i as f32 / 14.0;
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
    for i in 0..=7 {
        let y = 1.3 + 0.4 * i as f32;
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
        SHADE,
    );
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
    let navy = [0.012, 0.02, 0.05];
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
            let paint = if (i + j) % 2 == 0 { WHITE } else { DARK };
            out.block(vec3(x - 0.5, y, -0.62), vec3(x, y + 0.5, -0.58), paint);
        }
    }
    let middle = -across * 0.5;
    out.block(
        vec3(middle - 3.3, FOOT - 1.0, -0.6),
        vec3(middle + 3.3, FOOT - 0.1, -0.4),
        DARK,
    );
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
    const HIGH: f32 = 8.0;
    let mut out = Shape::default();
    for x in [0.0, -across] {
        out.beam(Vec3::X * x, vec3(x, HIGH + 0.4, 0.0), 0.12, STEEL);
    }
    let many = (across / 0.55) as u32;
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
        let tip = (a + b) * 0.5 - vec3(0.0, 0.62, 0.12);
        out.sheet([a, tip, tip, b], COLOURS[i as usize % 4]);
    }
    out
}

/// The round tower where the pits end: floors of glass between pale rings.
pub fn tower() -> Shape {
    const SIDES: u32 = 28;
    let mut out = Shape::default();
    let middle = vec3(11.0, 0.0, 11.0);
    let mut ring = |radius: f32, (low, high): (f32, f32), paint: Paint| {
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
    ring(7.5, (0.0, 15.0), [0.02, 0.028, 0.035]);
    for floor in 0..4 {
        let y = 3.4 + floor as f32 * 3.6;
        ring(9.0 + floor as f32 * 0.5, (y, y + 1.1), PALE);
        ring(
            9.05 + floor as f32 * 0.5,
            (y + 0.45, y + 0.6),
            [2.2, 2.2, 2.1],
        );
    }
    ring(11.5, (15.2, 15.7), PALE);
    out
}
