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
        let bed = smoothstep(0.003, 0.0065, -p.bend * side);
        let lateral = (p.half + PAST + BEHIND_GRAVEL * bed) * side;
        let way = self.at(s);
        let right = Vec3::new(way.right.x, 0.0, way.right.z).normalize();
        let behind = way.pos + right * (lateral + 2.0 * side);
        let own = (self.nearest(behind.x, behind.z).1 - lateral - 2.0 * side).abs() < 0.4;
        own.then_some(lateral)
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
        let many = self.walls.len();
        let here = (s / self.length() * many as f32) as usize;
        // In a bend two pieces on the inside can be as near as the one beside us.
        for i in here + many - 2..=here + many + 2 {
            let pieces = self.walls[i % many].iter().flatten();
            out.extend(pieces.filter(|solid| solid.distance(Vec2::new(x, z)) < reach));
        }
    }
}
