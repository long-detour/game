//! What stops a car in the yard behind the big stand: walls, the fence, and whatever is parked there.

use super::{Lap, yard};
use crate::Solid;
use glam::{Vec2, Vec3};

/// The stand's two ends, and its stair towers: where the first begins along the track, from one to the
/// next, how long each is and how far it stands out from the wall.
const ENDS: f32 = 19.0;
const TOWERS: (f32, f32, f32, f32) = (-278.4, 64.0, 5.2, 4.2);
/// Along the track and to the left, and half as thick as they are.
const MASTS: ([f32; 4], f32, f32) = ([-96.0, -32.0, 32.0, 96.0], 58.3, 0.25);
/// Motorhomes: half as long and half as wide.
const HOMES: ([f32; 4], f32, [f32; 2]) = ([-87.0, -23.0, 41.0, 105.0], 71.3, [7.1, 1.1]);
/// A visitor's car, in the same way.
const CAR: [f32; 2] = [2.2, 0.9];
/// Long walls are kept in pieces, so that what's near is soon found.
const PIECE: f32 = 8.0;

/// By `PIECE`s along the track, from the stand's beginning.
pub(super) struct Behind(Vec<Vec<Solid>>);

impl Behind {
    pub fn none() -> Self {
        Self(vec![])
    }

    pub fn new(lap: &Lap) -> Self {
        let many = ((yard::WALL.1 - yard::WALL.0) / PIECE).ceil() as usize + 1;
        let mut all = Self(vec![vec![]; many]);
        let (from, to, back) = yard::WALL;
        let ends = yard::YARD;
        all.line(lap, (from, back), (to, back), 0.15, true);
        for s in [from, to] {
            all.line(lap, (s, ENDS), (s, back), 0.15, true);
        }
        let (first, next, long, out) = TOWERS;
        for i in 0..10 {
            let (a, b) = (first + next * i as f32, first + next * i as f32 + long);
            all.line(lap, (a, back + out), (b, back + out), 0.1, true);
            all.line(lap, (a, back), (a, back + out), 0.1, true);
            all.line(lap, (b, back), (b, back + out), 0.1, true);
        }
        let gate = (yard::GATE - yard::OPEN, yard::GATE + yard::OPEN);
        for (a, b) in [(ends.0, gate.0), (gate.1, ends.1)] {
            all.line(lap, (a, yard::FENCE), (b, yard::FENCE), 0.1, true);
        }
        for s in [ends.0, ends.1] {
            all.line(lap, (s, back), (s, yard::FENCE), 0.25, true);
        }
        for s in MASTS.0 {
            all.line(lap, (s, MASTS.1), (s, MASTS.1), MASTS.2, false);
        }
        let (homes, left, [long, wide]) = HOMES;
        for s in homes {
            let half = long - wide;
            all.line(lap, (s - half, left), (s + half, left), wide, true);
        }
        for car in yard::parked() {
            let (sin, cos) = car.turn.sin_cos();
            let (ds, dl) = (cos * (CAR[0] - CAR[1]), sin * (CAR[0] - CAR[1]));
            let (a, b) = ((car.s - ds, car.left - dl), (car.s + ds, car.left + dl));
            all.line(lap, a, b, CAR[1], false);
        }
        all
    }

    /// From one place to another: each metres along, and metres left of the track's middle.
    fn line(&mut self, lap: &Lap, a: (f32, f32), b: (f32, f32), radius: f32, wall: bool) {
        let at = |(s, left): (f32, f32)| {
            let frame = lap.at(s);
            let right = Vec3::new(frame.right.x, 0.0, frame.right.z).normalize();
            let p = frame.pos - right * left;
            Vec3::new(p.x, lap.height(p.x, p.z), p.z)
        };
        let far = (b.0 - a.0).hypot(b.1 - a.1);
        let pieces = (far / PIECE).ceil().max(1.0);
        let on = |i: f32| {
            let t = i / pieces;
            (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
        };
        for i in 0..pieces as i32 {
            let (from, to) = (on(i as f32), on(i as f32 + 1.0));
            let piece = self
                .piece((from.0 + to.0) * 0.5)
                .clamp(0, self.0.len() as i32 - 1);
            self.0[piece as usize].push(Solid {
                a: at(from),
                b: at(to),
                radius,
                wall,
            });
        }
    }

    fn piece(&self, s: f32) -> i32 {
        ((s - yard::WALL.0) / PIECE).floor() as i32
    }

    /// Those within `reach` of a place that is `s` along, counted from the start line both ways.
    pub fn near(&self, s: f32, place: Vec2, reach: f32, out: &mut Vec<Solid>) {
        let i = self.piece(s);
        // No piece is longer than `PIECE`, and the widest thing is a metre to a side.
        let far = ((reach + 1.2 + PIECE * 0.5) / PIECE).ceil() as i32;
        for k in (i - far).max(0)..(i + far + 1).min(self.0.len() as i32) {
            let near = self.0[k as usize].iter();
            out.extend(near.filter(|solid| solid.distance(place) < reach));
        }
    }
}
