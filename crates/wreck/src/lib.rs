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
    awake: bool,
    /// What it did last: something that only leans on it is answered with the same again.
    last: Leaning,
    /// Joules that went into the metal.
    pub taken: f32,
}

/// Where the points in touch had to be, summed up, and what they pushed back with.
#[derive(Clone, Copy, Debug, Default)]
struct Leaning {
    count: usize,
    levels: f32,
    push: Push,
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
            awake: false,
            last: Leaning::default(),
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
        self.awake
    }

    /// How far the metal at a place in the car's frame has moved.
    pub fn moved_at(&self, p: Vec3) -> Vec3 {
        let last = Vec3::new(ACROSS as f32, UP as f32, ALONG as f32) - 1.0;
        let grid = ((p - Self::LOW) / (Self::HIGH - Self::LOW) * last).clamp(Vec3::ZERO, last);
        let cell = grid.floor().min(last - 1.0);
        let t = grid - cell;
        let first = cell.x as usize + ACROSS * (cell.y as usize + UP * cell.z as usize);
        let row = |i: usize| self.moved[i].lerp(self.moved[i + 1], t.x);
        let face = |i: usize| row(i).lerp(row(i + ACROSS), t.y);
        face(first).lerp(face(first + ACROSS * UP), t.z)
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
        if contacts.is_empty() && !self.awake {
            return Push::default();
        }
        let levels = contacts.iter().map(|c| c.level).sum::<f32>();
        let same = (levels - self.last.levels).abs() < STILL * contacts.len() as f32;
        if !self.awake && same && contacts.len() == self.last.count {
            return self.last.push;
        }
        let (before, taken) = (self.moved, self.taken);
        let dt2 = dt * dt;
        for bar in &mut self.bars {
            bar.pushed = Vec3::ZERO;
            bar.gives = bar.spring / dt2;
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
        self.note(&before);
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
        self.last = Leaning {
            count: contacts.len(),
            levels,
            push,
        };
        push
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

    fn note(&mut self, before: &[Vec3; POINTS]) {
        let mut most = 0.0f32;
        for (now, was) in self.moved.iter().zip(before) {
            most = most.max(now.distance_squared(*was));
        }
        let still = most < STILL * STILL;
        if !still {
            self.version += 1;
        }
        self.awake = !still;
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
