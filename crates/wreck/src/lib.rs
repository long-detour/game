//! How a car gives way: a coarse cage of points in the car's own frame, joined by bars that yield.
//!
//! The car itself stays a rigid body. What it hits pushes points of the cage; the bars push back,
//! up to the force at which steel gives, and past that they stay bent. A bar holds its ends where they
//! belong, along it and across it, as in a welded frame. What the
//! bars push back with is what slows the car, so the energy of the crash goes into the metal.
//!
//! The cage has no speed of its own, so it can't shake, and it only ever takes energy. It works
//! only while something touches it, and always in the same order: the same crash, the same wreck.
//! The numbers are SI, and the frame is the car's: right = +X, up = +Y, forward = -Z.

mod cage;

use cage::{Bar, bars, held, place};
use glam::Vec3;

/// Points across, up and along.
pub const ACROSS: usize = 5;
pub const UP: usize = 3;
pub const ALONG: usize = 9;
pub const POINTS: usize = ACROSS * UP * ALONG;

/// How far from a point its metal reaches.
pub const REACH: f32 = 0.10;

/// Passes over all bars in one push.
const PASSES: usize = 6;
/// One over a point's weight in kg. It has to be moved out of the way, but keeps no speed.
const LIGHT: f32 = 0.5;
/// Smaller moves than this in one push are rest.
const STILL: f32 = 1e-4;
/// After this many pushes that bend next to nothing, it has settled. Then it only springs, until
/// something presses it in by this much, in metres, with this many newtons for a metre.
const CALM: u8 = 24;
const LEANS: f32 = 4e-3;
const STIFF: f32 = 2e6;
/// Joules in one push that are no crash.
const LEANING: f32 = 10.0;

/// What a push gives back to the car, in its frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct Push {
    pub force: Vec3,
    /// Where that works.
    pub at: Vec3,
}

#[derive(Clone, Debug)]
pub struct Wreck {
    moved: [Vec3; POINTS],
    bars: Vec<Bar>,
    version: u32,
    /// Pushes since something last bent for good.
    calm: u8,
    /// Joules that went into the metal.
    pub taken: f32,
}

/// Something in the way of a point: it may not go below `level` along `out`.
struct Contact {
    point: usize,
    out: Vec3,
    level: f32,
    pressed: f32,
}

impl Default for Wreck {
    fn default() -> Self {
        Self::new()
    }
}

impl Wreck {
    /// The corners of the cage: metal outside follows its nearest part.
    pub const LOW: Vec3 = Vec3::new(-0.76, 0.24, -1.95);
    pub const HIGH: Vec3 = Vec3::new(0.76, 0.88, 2.05);

    /// A whole car.
    pub fn new() -> Self {
        Self {
            moved: [Vec3::ZERO; POINTS],
            bars: bars(),
            version: 0,
            calm: CALM,
            taken: 0.0,
        }
    }

    /// How far each point is from where it was made: `x` changes fastest, then `y`, then `z`.
    pub fn moved(&self) -> &[Vec3; POINTS] {
        &self.moved
    }

    /// Changes only when something has bent.
    pub fn version(&self) -> u32 {
        self.version
    }

    /// False for a car at rest in its shape: then there's nothing to work out.
    pub fn awake(&self) -> bool {
        self.calm < CALM
    }

    /// The first point of the cell that `p` is in, and where in it.
    fn cell(p: Vec3) -> (usize, Vec3) {
        let last = Vec3::new(ACROSS as f32, UP as f32, ALONG as f32) - 1.0;
        let grid = ((p - Self::LOW) / (Self::HIGH - Self::LOW) * last).clamp(Vec3::ZERO, last);
        let cell = grid.floor().min(last - 1.0);
        let first = cell.x as usize + ACROSS * (cell.y as usize + UP * cell.z as usize);
        (first, grid - cell)
    }

    /// How far the metal at a place in the car's frame has moved.
    pub fn moved_at(&self, p: Vec3) -> Vec3 {
        let (first, t) = Self::cell(p);
        let row = |i: usize| self.moved[i].lerp(self.moved[i + 1], t.x);
        let face = |i: usize| row(i).lerp(row(i + ACROSS), t.y);
        face(first).lerp(face(first + ACROSS * UP), t.z)
    }

    /// The same as it's drawn: each cell of the cage is six pieces that stay flat, with hard folds
    /// between them, as sheet metal has. For all that sits on the metal one sees, and the same as `moved`
    /// in `game/src/look/bent.wesl`. What the car hits is worked out with the smooth one above, which
    /// comes to rest against a tree.
    pub fn folded_at(&self, p: Vec3) -> Vec3 {
        let (first, t) = Self::cell(p);
        // From the cell's first corner to its last, along the longest way first.
        let mut ways = [(t.x, 1), (t.y, ACROSS), (t.z, ACROSS * UP)];
        ways.sort_by(|a, b| b.0.total_cmp(&a.0));
        let (mut at, mut from) = (first, self.moved[first]);
        let mut moved = from;
        for (share, step) in ways {
            at += step;
            moved += (self.moved[at] - from) * share;
            from = self.moved[at];
        }
        moved
    }

    /// Everything the cage does in `dt` seconds. `touch` says for a ball in the car's frame, of
    /// the size [`REACH`], which way is out of what it's in, and how deep it is.
    pub fn press(&mut self, dt: f32, touch: impl Fn(Vec3) -> Option<(Vec3, f32)>) -> Push {
        let mut contacts: Vec<Contact> = (0..POINTS)
            .filter(|&point| !held(point))
            .filter_map(|point| {
                let at = place(point) + self.moved[point];
                let (out, depth) = touch(at)?;
                Some(Contact {
                    point,
                    out,
                    level: self.moved[point].dot(out) + depth,
                    pressed: 0.0,
                })
            })
            .collect();
        // Let go, it stays as it is. The few millimetres it would spring back can't be seen, and a
        // car leaning on a tree would buzz with them for ever.
        if contacts.is_empty() {
            self.calm = CALM;
            return Push::default();
        }
        if !self.awake() && self.leans(&mut contacts, dt * dt) {
            return total(&contacts, &self.moved, dt * dt);
        }
        let (before, taken) = (self.moved, self.taken);
        let dt2 = dt * dt;
        for bar in &mut self.bars {
            bar.pushed = Vec3::ZERO;
            bar.gives = bar.spring / dt2;
        }
        for contact in &mut contacts {
            contact.pressed = 0.0;
        }
        for pass in 0..PASSES {
            self.pull(dt2, pass % 2 == 1);
            for contact in &mut contacts {
                let short = contact.level - self.moved[contact.point].dot(contact.out);
                let now = (contact.pressed + short / LIGHT).max(0.0);
                self.moved[contact.point] += contact.out * (now - contact.pressed) * LIGHT;
                contact.pressed = now;
            }
        }
        self.give(dt2);
        self.note(&before, taken);
        let mut push = total(&contacts, &self.moved, dt2);
        // The passes are too few to get the force quite right, so the energy sets it: what the
        // metal took, the car has to lose.
        let given: f32 = contacts
            .iter()
            .map(|c| c.pressed / dt2 * (self.moved[c.point] - before[c.point]).dot(c.out))
            .sum();
        let took = self.taken - taken;
        if given > 0.0 && took > given {
            push.force *= (took / given).min(3.0);
        }
        push
    }

    /// Whether a settled cage is pressed by no more than it springs, and how hard it answers then.
    fn leans(&self, contacts: &mut [Contact], dt2: f32) -> bool {
        contacts.iter_mut().all(|contact| {
            let short = contact.level - self.moved[contact.point].dot(contact.out);
            contact.pressed = short.max(0.0) * STIFF * dt2;
            short < LEANS
        })
    }

    /// One pass: each bar pushes its ends back to where they belong, no harder than it can. There
    /// and back again, so that left and right get the same.
    fn pull(&mut self, dt2: f32, back: bool) {
        let count = self.bars.len();
        for i in 0..count {
            let bar = &mut self.bars[if back { count - 1 - i } else { i }];
            let [a, b] = bar.ends.map(usize::from);
            let off = self.moved[b] - self.moved[a] - bar.bent;
            let wanted = (off + bar.pushed * bar.gives) / (bar.light + bar.gives);
            let now = (bar.pushed - wanted).clamp_length_max(bar.holds(off) * dt2);
            let step = (now - bar.pushed) * LIGHT;
            bar.pushed = now;
            self.moved[a] -= step * bar.free[0];
            self.moved[b] += step * bar.free[1];
        }
    }

    /// Bars that pushed as hard as they can stay as they are now.
    fn give(&mut self, dt2: f32) {
        for bar in &mut self.bars {
            let [a, b] = bar.ends.map(usize::from);
            let off = self.moved[b] - self.moved[a] - bar.bent;
            let most = bar.holds(off) * dt2;
            if bar.pushed.length_squared() < most * most * 0.998 {
                continue;
            }
            let bent = self.moved[b] - self.moved[a] + bar.pushed * bar.gives;
            self.taken += bent.distance(bar.bent) * bar.strength;
            bar.bent = bent;
            bar.harden();
        }
    }

    fn note(&mut self, before: &[Vec3; POINTS], taken: f32) {
        let far = |(now, was): (&Vec3, &Vec3)| now.distance_squared(*was) > STILL * STILL;
        if self.moved.iter().zip(before).any(far) {
            self.version += 1;
        }
        self.calm = if self.taken > taken + LEANING {
            0
        } else {
            (self.calm + 1).min(CALM)
        };
    }
}

fn total(contacts: &[Contact], moved: &[Vec3; POINTS], dt2: f32) -> Push {
    let (mut force, mut middle, mut sum) = (Vec3::ZERO, Vec3::ZERO, 0.0);
    for contact in contacts {
        let f = contact.pressed / dt2;
        force += contact.out * f;
        middle += (place(contact.point) + moved[contact.point] - contact.out * REACH) * f;
        sum += f;
    }
    Push {
        force,
        at: if sum > 0.0 { middle / sum } else { Vec3::ZERO },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flat_pieces_and_curves_agree_at_every_point_and_where_all_move_alike() {
        let mut wreck = Wreck::new();
        for (point, moved) in wreck.moved.iter_mut().enumerate() {
            // Any numbers that differ from point to point.
            let i = point as f32;
            *moved = Vec3::new((i * 1.7).sin(), (i * 0.9).cos(), (i * 2.3).sin()) * 0.2;
        }
        for point in 0..POINTS {
            let at = place(point);
            assert!(wreck.folded_at(at).distance(wreck.moved[point]) < 1e-3);
            assert!(wreck.moved_at(at).distance(wreck.moved[point]) < 1e-3);
        }
        wreck.moved = [Vec3::new(0.1, 0.0, 0.3); POINTS];
        let between = Vec3::new(0.11, 0.5, -1.33);
        assert!(wreck.folded_at(between).distance(wreck.moved_at(between)) < 1e-5);
    }
}
