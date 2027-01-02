//! What stops a car beside the lap: one rail or wall on each side, and where that is. Whatever is
//! drawn there stands on the same line.

use super::{Lap, smoothstep};
use crate::Solid;
use glam::{Vec2, Vec3};

/// Metres between the line's points.
const STEP: f32 = 5.0;
/// Round the lap the rail stands so far past the asphalt, and so much further behind a bed of gravel.
const PAST: f32 = 9.0;
const BEHIND_GRAVEL: f32 = 17.5;
/// On straights it stands this much further out, for a wide lawn, where there's room for it and for what
/// stands behind; and it drifts there by no more than so much a metre, for a car that slides along it.
const WIDER: f32 = 5.5;
const BEHIND: f32 = 5.0;
const DRIFT: f32 = 0.09;
/// Before gravel it swings out by so much a metre, and after it comes back by so much: gently, or it
/// would be a wall across the way of a car that slides along it.
const OPENS: f32 = 0.6;
const CLOSES: f32 = 0.18;
/// From this bend on, 1/m, old tyres stand before it, so thick.
const TYRES: f32 = 0.0125;
const TYRE: f32 = 0.75;
/// On the start straight, metres from the start line: from, to, and metres right of the middle.
const STRAIGHT: (f32, f32) = (-440.0, 345.0);
const STAND: f32 = -12.0;
const PITS: [(f32, f32, f32); 2] = [(-320.0, 264.0, 10.0), (264.0, 345.0, 13.0)];
/// Half as thick as it stops a car.
const THICK: f32 = 0.2;

impl Lap {
    /// The front of the rail or wall on that side (-1 left, 1 right), metres right of the middle. There's
    /// none where the other side of the lap is nearer, nor before the pits.
    pub fn barrier(&self, s: f32, side: f32) -> Option<f32> {
        let s = s.rem_euclid(self.length());
        let before = s - self.length();
        let from_start = if before > STRAIGHT.0 { before } else { s };
        if from_start < STRAIGHT.1 {
            return if side < 0.0 {
                Some(STAND)
            } else {
                let here = |&&(from, to, _): &&(f32, f32, f32)| (from..to).contains(&from_start);
                PITS.iter().find(here).map(|pits| pits.2)
            };
        }
        let p = self.sample(s);
        let lateral = (p.half + PAST + self.wider(s, side)) * side;
        self.owns(s, lateral + 2.0 * side).then_some(lateral)
    }

    /// Whether no other part of the lap is nearer to what's so far to the right of the middle.
    fn owns(&self, s: f32, lateral: f32) -> bool {
        let way = self.at(s);
        let right = Vec3::new(way.right.x, 0.0, way.right.z).normalize();
        let there = way.pos + right * lateral;
        (self.nearest(there.x, there.z).1 - lateral).abs() < 0.4
    }

    fn wider(&self, s: f32, side: f32) -> f32 {
        let n = self.wider.len();
        if n == 0 {
            return 0.0;
        }
        let u = s / self.length() * n as f32;
        let (i, t) = (u as usize % n, u.fract());
        let k = usize::from(side > 0.0);
        self.wider[i][k] * (1.0 - t) + self.wider[(i + 1) % n][k] * t
    }

    /// For every `STEP` of the way, how much further out the rail can stand.
    pub(super) fn room(&self) -> Vec<[f32; 2]> {
        let many = (self.length() / STEP).round() as usize;
        let step = self.length() / many as f32;
        let mut room: Vec<[f32; 2]> = (0..many)
            .map(|i| {
                let s = i as f32 * step;
                // The straight has its own line.
                if s < STRAIGHT.1 + STEP || s > self.length() + STRAIGHT.0 - STEP {
                    return [0.0; 2];
                }
                let half = self.sample(s).half;
                [-1.0, 1.0].map(|side| {
                    let fits = |wide: &f32| self.owns(s, (half + PAST + wide + BEHIND) * side);
                    let tries = (1..=11).map(|k| k as f32 * WIDER / 11.0);
                    tries.take_while(fits).last().unwrap_or(0.0)
                })
            })
            .collect();
        // Twice round, for it's a ring, forwards and back.
        for i in (0..many * 2).chain((0..many * 2).rev()) {
            let near = [(i + 1) % many, (i + many - 1) % many].map(|j| room[j]);
            for (k, wide) in room[i % many].iter_mut().enumerate() {
                *wide = wide.min(near[0][k].min(near[1][k]) + DRIFT * step);
            }
        }
        for (k, side) in [-1.0, 1.0].into_iter().enumerate() {
            let gravel = self.behind_gravel(side, many);
            for (row, out) in room.iter_mut().zip(gravel) {
                row[k] = row[k].max(out);
            }
        }
        room
    }

    /// The same for the beds of gravel on that side: how much further out it has to stand.
    fn behind_gravel(&self, side: f32, many: usize) -> Vec<f32> {
        let step = self.length() / many as f32;
        let bed = |s: f32| {
            let bend = self.sample(s.rem_euclid(self.length())).bend;
            BEHIND_GRAVEL * smoothstep(0.003, 0.0065, -bend * side)
        };
        // A bed may begin between two points.
        let around = |i: usize| (-5..=5).map(move |k| bed(i as f32 * step + k as f32 * step / 5.0));
        let mut out: Vec<f32> = (0..many).map(|i| around(i).fold(0.0, f32::max)).collect();
        for i in 0..many * 2 {
            out[(i + 1) % many] = out[(i + 1) % many].max(out[i % many] - CLOSES * step);
        }
        for i in (0..many * 2).rev() {
            out[i % many] = out[i % many].max(out[(i + 1) % many] - OPENS * step);
        }
        out
    }

    /// Both sides' pieces, for every `STEP` of the way.
    pub(super) fn walls(&self) -> Vec<[Option<Solid>; 2]> {
        let many = (self.length() / STEP).round() as usize;
        let step = self.length() / many as f32;
        let front = |i: usize, side: f32| {
            let s = (i % many) as f32 * step;
            let lateral = self.barrier(s, side)?;
            let tyres = -self.sample(s).bend * side > TYRES && self.barrier(s, side).is_some();
            let out = lateral.abs() + THICK - if tyres { TYRE } else { 0.0 };
            let way = self.at(s);
            let right = Vec3::new(way.right.x, 0.0, way.right.z).normalize();
            Some(way.pos + right * out * side)
        };
        (0..many)
            .map(|i| {
                [-1.0, 1.0].map(|side| {
                    Some(Solid {
                        a: front(i, side)?,
                        b: front(i + 1, side)?,
                        radius: THICK,
                        wall: true,
                    })
                })
            })
            .collect()
    }

    /// Those within `reach` of a place, seen from above.
    pub fn solids_near(&self, x: f32, z: f32, reach: f32, out: &mut Vec<Solid>) {
        let (s, lateral) = self.nearest(x, z);
        // None stands nearer to the asphalt than this.
        if lateral.abs() + reach < self.sample(s).half + 2.0 {
            return;
        }
        // Nothing of the yard is nearer to the track than the stand's ends.
        if lateral - reach < -18.0 {
            let before = s - self.length();
            let from_start = if s > self.length() * 0.5 { before } else { s };
            self.behind.near(from_start, Vec2::new(x, z), reach, out);
        }
        let many = self.walls.len();
        let here = (s / self.length() * many as f32) as usize;
        // In a bend two pieces on the inside can be as near as the one beside us.
        for i in here + many - 2..=here + many + 2 {
            let pieces = self.walls[i % many].iter().flatten();
            out.extend(pieces.filter(|solid| solid.distance(Vec2::new(x, z)) < reach));
        }
    }
}
