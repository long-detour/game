//! The stand's seats and the people in them.

use super::shape::{Paint, Shape};
use bevy::math::Vec3;

/// A seat, or somebody in it.
pub fn sit(out: &mut Shape, at: Vec3, taken: bool, seats: Paint, luck: impl Fn(u32) -> f32) {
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
