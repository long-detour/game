//! The roofed stand with its seats and the people in them.

use super::{
    pieces::{BAY, CONCRETE, DARK, GREEN, PALE, SHADE, STEEL},
    shape::{Paint, Shape, unit},
    surface::Stuff,
};
use bevy::math::{Vec3, vec3};

/// A roofed stand, 8 m of it: steps with seats and people, `deep` rows, under a roof on girders.
/// `seats` is the colour of the empty ones; `number` tells one bay from the next.
pub fn stand(rows: u32, seats: Paint, number: u32) -> Shape {
    const RISE: f32 = 0.46;
    const DEPTH: f32 = 0.82;
    let mut out = Shape::default();
    let front = 2.3;
    out.block(vec3(0.0, 0.0, 0.0), vec3(0.25, front + 0.9, BAY), CONCRETE);
    // Green sheets below, and a dark band for the boards over them.
    out.of(Stuff::Ribs)
        .block(vec3(-0.05, 0.25, 0.1), vec3(0.0, 1.9, BAY - 0.1), GREEN);
    out.of(Stuff::Sheet)
        .block(vec3(-0.06, 1.95, 0.0), vec3(0.0, 3.1, BAY), DARK);
    if number % 2 == 0 {
        let at = |y: f32, z: f32| vec3(-0.08, y, z);
        let name = [0, 1, 4, 3, 2, 5, 6, 7][number as usize / 2 % 8];
        out.board(
            [at(2.0, 1.8), at(2.0, 6.0), at(3.05, 6.0), at(3.05, 1.8)],
            name,
            0.85,
        );
    }
    out.of(Stuff::Concrete);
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
    roof(
        &mut out,
        0.6 + rows as f32 * DEPTH,
        front + rows as f32 * RISE + 4.6,
    );
    out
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
    out.of(Stuff::Sheet);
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
