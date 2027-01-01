//! The roofed stand with its seats and the people in them.

use super::{
    pieces::{BAY, CONCRETE, PALE, SHADE, STEEL},
    shape::{Paint, Shape, unit},
    surface::Stuff,
};
use bevy::math::{Vec2, Vec3, vec3};

const RISE: f32 = 0.46;
pub const DEPTH: f32 = 0.82;
/// How high the first row is, over the wall with the boards.
pub const FRONT: f32 = 2.5;
/// The panels under the names.
const TEAL: Paint = [0.12, 0.23, 0.25];
/// A clipped hedge along the front.
const HEDGE: Paint = [0.03, 0.12, 0.035];
/// The gallery's posts and its floor, and railings.
const GALLERY: Paint = [0.26, 0.27, 0.27];
/// The roof from below.
const UNDER: Paint = [0.22, 0.47, 0.54];
const DIM: Paint = [0.1, 0.12, 0.125];

/// Where a row's floor begins, and how high it is.
pub fn step(row: u32) -> (f32, f32) {
    (0.6 + row as f32 * DEPTH, FRONT + row as f32 * RISE)
}

/// Where the last of so many rows ends.
pub fn last(rows: u32) -> (f32, f32) {
    step(rows)
}

/// The lower edge of the roof, over the `back`, and the upper one, over the front.
pub fn eaves(back: f32, wall: f32) -> (Vec2, Vec2) {
    (Vec2::new(back + 0.5, wall), Vec2::new(-1.5, wall + 2.2))
}

/// A roofed stand, 8 m of it: so many `rows` of seats with people in groups, a dark gallery behind
/// them, and a roof on girders. `seats` is the colour of the seats; `number` tells the bays apart.
pub fn stand(rows: u32, seats: Paint, number: u32) -> Shape {
    let mut out = Shape::default();
    boards(&mut out, number);
    out.of(Stuff::Concrete);
    // Every other bay has steps in its middle.
    let steps = |seat: u32| number % 2 == 1 && (6..8).contains(&seat);
    for row in 0..rows {
        let (x, y) = step(row);
        let tone = CONCRETE.map(|c| c * 0.7);
        let at = |x: f32, y: f32, z: f32| vec3(x, y, z);
        let (low, next) = (y - RISE, x + DEPTH);
        out.face(
            [
                at(x, low, 0.0),
                at(x, low, BAY),
                at(x, y, BAY),
                at(x, y, 0.0),
            ],
            tone,
        );
        out.face(
            [
                at(x, y, 0.0),
                at(x, y, BAY),
                at(next, y, BAY),
                at(next, y, 0.0),
            ],
            tone,
        );
        for seat in (0..14).filter(|&seat| !steps(seat)) {
            let z = 0.49 + seat as f32 * 0.54;
            let luck = |k: u32| unit(number * 977 + row * 31 + seat, k);
            // People come in groups, and most seats are empty.
            let group = unit(number * 53 + (seat + row) / 4, 40 + row / 3);
            let taken = luck(1) < if group < 0.4 { 0.75 } else { 0.08 };
            out.small(true);
            sit(&mut out, vec3(x + 0.42, y, z), taken, seats, luck);
            out.small(false);
        }
    }
    let (back, high) = last(rows);
    gallery(&mut out, (back, high), number);
    roof(&mut out, back + 5.0, high + 7.2);
    out
}

/// The wall in front of the first row, with names along it, as large as it allows.
fn boards(out: &mut Shape, number: u32) {
    out.block(vec3(0.0, 0.0, 0.0), vec3(0.25, FRONT + 0.5, BAY), CONCRETE);
    out.of(Stuff::Ribs)
        .block(vec3(-0.05, 0.2, 0.1), vec3(0.0, 1.35, BAY - 0.1), TEAL);
    hedge(out, number);
    let dark = [0.012, 0.017, 0.022];
    out.of(Stuff::Sheet)
        .block(vec3(-0.06, 1.4, 0.0), vec3(0.0, FRONT + 0.5, BAY), dark);
    // Mostly the two dark ones, as one long band.
    let name = [0, 4, 0, 0, 4, 0, 0, 4, 0, 4][number as usize % 10];
    let at = |y: f32, z: f32| vec3(-0.08, y, z);
    let (low, high) = (1.45, 2.95);
    out.board(
        [at(low, 1.0), at(low, 7.0), at(high, 7.0), at(high, 1.0)],
        name,
        1.4,
    );
    for y in [0.25, 0.5] {
        let rail = vec3(0.1, FRONT + 0.5 + y, 0.0);
        out.beam(rail, rail + Vec3::Z * BAY, 0.05, DIM);
    }
}

/// Leaves in lumps, a metre high: one sees no more of it through the fence.
fn hedge(out: &mut Shape, number: u32) {
    const LUMPS: u32 = 10;
    let wide = BAY / LUMPS as f32;
    out.of(Stuff::Concrete);
    let ridge = |i: u32, k: u32| {
        let any = unit(number * LUMPS + i, k);
        (i as f32 * wide, 0.9 + 0.25 * any, -1.5 - 0.25 * any)
    };
    for i in 0..LUMPS {
        // The next bay's first ridge is this one's last.
        let ((z0, y0, x0), (z1, y1, x1)) = (ridge(i, 61), ridge(i + 1, 61));
        let paint = HEDGE.map(|c| c * (0.6 + 0.8 * unit(number * LUMPS + i, 62)));
        out.face(
            [
                vec3(x0, 0.0, z0),
                vec3(x1, 0.0, z1),
                vec3(x1, y1, z1),
                vec3(x0, y0, z0),
            ],
            paint,
        );
        out.face(
            [
                vec3(x0, y0, z0),
                vec3(x1, y1, z1),
                vec3(-0.5, y1, z1),
                vec3(-0.5, y0, z0),
            ],
            paint.map(|c| c * 1.3),
        );
    }
}

/// What's behind the last row: a wall with doors, a balcony over it, and dark glass.
fn gallery(out: &mut Shape, (back, high): (f32, f32), number: u32) {
    const BALCONY: f32 = 2.9;
    out.of(Stuff::Concrete);
    let wall = |x: f32, (y0, y1): (f32, f32), (z0, z1): (f32, f32)| {
        [
            vec3(x, y0, z0),
            vec3(x, y0, z1),
            vec3(x, y1, z1),
            vec3(x, y1, z0),
        ]
    };
    let ground = high - RISE;
    out.face(
        wall(back + 0.6, (ground, high + BALCONY), (0.0, BAY)),
        SHADE.map(|c| c * 9.0),
    );
    out.block(
        vec3(back - 0.3, high + BALCONY, 0.0),
        vec3(back + 5.0, high + BALCONY + 0.3, BAY),
        GALLERY,
    );
    out.block(
        vec3(back - 0.1, ground, 0.1),
        vec3(back + 0.5, high + 7.0, 0.7),
        GALLERY,
    );
    // Behind the balcony a grey wall with a window in every bay.
    let behind = (high + BALCONY + 0.3, high + 7.2);
    out.face(wall(back + 3.0, behind, (0.0, BAY)), GALLERY);
    out.of(Stuff::Glass);
    let pane = (behind.0 + 0.9, behind.0 + 2.3);
    out.face(wall(back + 2.97, pane, (2.2, 6.2)), [0.006, 0.012, 0.012]);
    if number % 3 == 1 {
        out.face(
            wall(back + 0.55, (high, high + 2.2), (3.0, 5.0)),
            [0.006, 0.014, 0.014],
        );
    }
    out.of(Stuff::Sheet);
    for y in [0.6, 0.9, 1.2, 1.5] {
        let rail = vec3(back - 0.25, high + BALCONY + y, 0.0);
        out.beam(rail, rail + Vec3::Z * BAY, 0.05, DIM);
    }
    if number % 5 == 2 {
        let name = [3, 2, 7, 6][number as usize / 5 % 4];
        let at = |y: f32, z: f32| vec3(back - 0.34, high + BALCONY + y, z);
        out.board(
            [at(0.1, 0.9), at(0.1, 7.1), at(1.65, 7.1), at(1.65, 0.9)],
            name,
            3.0,
        );
    }
}

/// The wall at the `back`, and from its top at `wall` a roof on girders, out over the front.
fn roof(out: &mut Shape, back: f32, wall: f32) {
    out.of(Stuff::Ribs);
    out.sheet(
        [
            vec3(back, 0.0, 0.0),
            vec3(back, 0.0, BAY),
            vec3(back, wall, BAY),
            vec3(back, wall, 0.0),
        ],
        DIM,
    );
    // The roof rises towards the track, so that everybody sees it.
    let (low, lip) = eaves(back, wall);
    let (low, lip) = (low.extend(0.0), lip.extend(0.0));
    let along = Vec3::Z * BAY;
    out.face([low + along, lip + along, lip, low], UNDER);
    let up = Vec3::Y * 0.3;
    out.face(
        [low + up, lip + up, lip + up + along, low + up + along],
        PALE,
    );
    out.block(
        lip - vec3(0.15, 0.25, 0.0),
        lip + vec3(0.1, 0.45, BAY),
        PALE,
    );
    // A wide girder a bay, deep at the back and thin at the edge, and purlins from one to the next.
    out.of(Stuff::Sheet);
    let (girder, thick) = ([0.15, 0.2, 0.19], Vec3::Z * 0.34);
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
        out.beam(at, at + along, 0.16, [0.24, 0.29, 0.28]);
    }
    out.block(
        vec3(back - 0.5, 0.0, 0.0),
        vec3(back - 0.1, wall, 0.4),
        STEEL,
    );
}

/// A seat, or somebody in it.
fn sit(out: &mut Shape, at: Vec3, taken: bool, seats: Paint, luck: impl Fn(u32) -> f32) {
    if taken {
        somebody(out, at, luck);
    } else {
        empty(out, at, seats);
    }
}

fn empty(out: &mut Shape, at: Vec3, seats: Paint) {
    let wide = Vec3::Z * 0.22;
    let (back, high) = (at + Vec3::X * 0.2, Vec3::Y * 0.45);
    let (edge, seat) = (at - Vec3::X * 0.2, Vec3::Y * 0.2);
    let lean = high + Vec3::X * 0.06;
    out.face(
        [
            back - wide + seat * 0.6,
            back + wide + seat * 0.6,
            back + wide + lean,
            back - wide + lean,
        ],
        seats,
    );
    out.face(
        [
            edge - wide,
            edge + wide,
            edge + wide + seat,
            edge - wide + seat,
        ],
        seats.map(|c| c * 0.55),
    );
    out.face(
        [
            edge - wide + seat,
            edge + wide + seat,
            back + wide + seat,
            back - wide + seat,
        ],
        seats.map(|c| c * 0.85),
    );
}

const COATS: [Paint; 9] = [
    [0.02, 0.025, 0.04],
    [0.015, 0.016, 0.02],
    [0.03, 0.07, 0.2],
    [0.3, 0.3, 0.29],
    [0.03, 0.04, 0.05],
    [0.24, 0.03, 0.025],
    [0.4, 0.3, 0.04],
    [0.04, 0.09, 0.07],
    [0.36, 0.11, 0.03],
];

/// In a rain coat with the hood up, some under an umbrella: nothing that one can't see from the track.
fn somebody(out: &mut Shape, at: Vec3, luck: impl Fn(u32) -> f32) {
    let coat = COATS[(luck(2) * 8.99) as usize].map(|c| c * (1.1 + 0.9 * luck(3)));
    let tone = |k: f32| coat.map(|c| c * k);
    let (wide, tall) = (0.2 + 0.04 * luck(5), 0.5 + 0.12 * luck(4));
    // As far forward, up and aside as that, from the seat's middle.
    let p = |x: f32, y: f32, z: f32| at + Vec3::new(-x, 0.28 + y, z);
    let mut front = |a: [f32; 3], b: [f32; 3], paint: Paint| {
        let ([x0, y0, z0], [x1, y1, z1]) = (a, b);
        out.face(
            [p(x0, y0, -z0), p(x0, y0, z0), p(x1, y1, z1), p(x1, y1, -z1)],
            paint,
        );
    };
    // Shins, thighs, a coat that's widest at the elbows, and round shoulders.
    front(
        [0.34, -0.28, wide * 0.8],
        [0.3, 0.04, wide * 0.85],
        tone(0.4),
    );
    front([0.3, 0.04, wide * 0.85], [0.08, 0.06, wide], tone(0.95));
    front(
        [0.1, 0.04, wide],
        [0.06, tall * 0.45, wide * 1.2],
        tone(0.75),
    );
    front(
        [0.06, tall * 0.45, wide * 1.2],
        [0.02, tall * 0.86, wide],
        tone(1.0),
    );
    front(
        [0.02, tall * 0.86, wide],
        [-0.02, tall, wide * 0.45],
        tone(1.2),
    );
    // The hood: narrow at the neck and the crown.
    front([0.02, tall, 0.07], [0.05, tall + 0.11, 0.125], tone(0.8));
    front(
        [0.05, tall + 0.11, 0.125],
        [0.0, tall + 0.25, 0.07],
        tone(1.15),
    );
    let skin = [0.3, 0.17, 0.11].map(|c: f32| c * (0.5 + 0.7 * luck(6)));
    front([0.06, tall + 0.03, 0.05], [0.07, tall + 0.15, 0.065], skin);
    if luck(7) < 0.16 {
        umbrella(
            out,
            p(0.1, tall + 0.42, 0.0),
            COATS[(luck(8) * 4.99) as usize],
        );
    }
}

/// Six slopes from its tip at `top`.
fn umbrella(out: &mut Shape, top: Vec3, paint: Paint) {
    let rim = |i: u32| {
        let turn = i as f32 / 6.0 * std::f32::consts::TAU;
        top + Vec3::new(turn.cos() * 0.48, -0.2, turn.sin() * 0.48)
    };
    for i in 0..3 {
        // Two slopes at a time; from the track one sees the inside.
        let (a, b, c) = (rim(i * 2), rim(i * 2 + 1), rim(i * 2 + 2));
        out.sheet([top, c, b, a], paint.map(|k| k * (1.0 + 0.5 * i as f32)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// From below one sees the roof's dark side, from above its pale one.
    #[test]
    fn the_roof_is_dark_from_below() {
        let mut out = Shape::default();
        roof(&mut out, 12.0, 14.0);
        let looks = |paint: Paint| {
            let broad = |i: &usize| out.paints[*i] == paint && out.normals[*i].y.abs() > 0.5;
            let sum: f32 = (0..4)
                .flat_map(|k| (k..out.paints.len()).step_by(4).filter(broad).take(1))
                .map(|i| out.normals[i].y)
                .sum();
            sum
        };
        assert!(looks(UNDER) < 0.0, "{}", looks(UNDER));
        assert!(looks(PALE) > 0.0, "{}", looks(PALE));
    }
}
