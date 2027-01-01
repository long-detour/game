//! The coupe's doors, cut out of its skin and its cabin. Behind them the body has a hole that fits.

use super::{
    cabin::PLASTIC,
    coupe::BLACK,
    lids::Openings,
    nose::Holes,
    panels::Panel,
    shape::{Shape, hex, plastic},
    skin::{cabin, flank, flank_x, ring, shoulder},
};
use bevy::prelude::*;
use coach::{Fold, Hinge, Outline, Sheet, cut};

/// Its front and rear edge, and its lower one.
pub const FRONT_EDGE: f32 = -0.52;
pub const REAR_EDGE: f32 = 0.46;
pub const LOW_EDGE: f32 = 0.29;
/// Between the door and the body where they're cut. The folds take their radius off it, twice.
const GAP: f32 = 0.010;
const FOLD: Fold = Fold {
    radius: 0.003,
    deep: 0.045,
    steps: 2,
};
/// The window's frame: where round the cabin it begins and ends, and how high it goes.
const FRAME: ([f32; 2], f32) = ([1.085, 2.08], 0.955);
/// The door's skin ends in here, under the glass, metres from the middle of the car.
const UNDER_GLASS: f32 = 0.70;
/// How far under the windows the body reaches in.
const INWARDS: f32 = 0.045;
/// The windows' corners stand higher over the skin, so there it reaches in further: this is 5 for
/// the windows, see `ring`.
const ROUNDER: f32 = 3.0;

/// What cuts the right door out of the body. The left one is its mirror image.
pub struct Cutout {
    /// Where the cabin is, from above.
    cabin: Outline,
    skin: Outline,
    frame: Outline,
    lids: Openings,
    pub nose: Holes,
}

/// The skin's side rolled out flat: how far along the car, and how high, over the shoulder as well.
fn flat(p: Vec3) -> Vec2 {
    let low = shoulder(p.z);
    let over = if p.y > low {
        (flank_x(p.z, low) - p.x.abs()).max(0.0)
    } else {
        0.0
    };
    Vec2::new(p.z, p.y + over)
}

impl Cutout {
    pub fn new() -> Self {
        let skin = [
            Vec2::new(FRONT_EDGE, LOW_EDGE),
            Vec2::new(REAR_EDGE, LOW_EDGE),
            Vec2::new(REAR_EDGE, 3.0),
            Vec2::new(FRONT_EDGE, 3.0),
        ];
        let ([from, to], top) = FRAME;
        // The pillars aren't quite straight.
        let up = |i: usize| -0.6 + (top + 0.6) * i as f32 / 8.0;
        let frame: Vec<Vec2> = (0..=8)
            .map(|i| cabin(from, up(i)))
            .chain((0..=8).rev().map(|i| cabin(to, up(i))))
            .map(|at| Vec2::new(at.z, at.y))
            .collect();
        let belt: Vec<Vec2> = (0..48)
            .map(|i| {
                ring(i as f32 / 6.0, -0.66, 1.42, 0.735, ROUNDER)
                    .extend(0.0)
                    .xzy()
            })
            .map(|at| Vec2::new(at.x, at.z))
            .collect();
        Self {
            cabin: Outline::new(&belt, 0.02),
            skin: Outline::new(&skin, 0.045),
            frame: Outline::new(&frame, 0.02),
            lids: Openings::new(),
            nose: Holes::new(),
        }
    }

    /// Metres from the edge of the door's skin, less than 0 on it.
    fn skin(&self, p: Vec3) -> f32 {
        self.skin.distance(flat(p)).max(UNDER_GLASS - p.x.abs())
    }

    fn frame(&self, p: Vec3) -> f32 {
        self.frame.distance(Vec2::new(p.z, p.y))
    }

    /// What's left of the body's skin.
    pub fn body(&self, size: [usize; 2], inside: Vec3, at: impl Fn(f32, f32) -> Vec3) -> Sheet {
        cut(size, inside, Some(FOLD), at, |p| {
            // The cabin is open below its windows.
            let within = self.cabin.distance(Vec2::new(p.x, p.z)) + INWARDS;
            GAP - self
                .skin(p)
                .min(self.lids.distance(p))
                .min(self.nose.distance(p))
                .min(if p.y > 0.8 { within } else { 1.0 })
        })
    }

    /// What's left of a piece of the cabin's wall, which goes from `p` to `p` round it and from `t`
    /// to `t` upwards.
    pub fn wall(&self, piece: Piece) -> Sheet {
        piece.cut(Some(FOLD), |p| GAP - self.frame(p))
    }

    /// The rubber round the opening for the window's frame, right behind the gap.
    pub fn seal(&self, matte: &mut Shape) {
        let ([from, to], top) = FRAME;
        let steps = |a: f32, b: f32| (0..=12).map(move |i| a + (b - a) * i as f32 / 12.0);
        let path: Vec<Vec3> = steps(0.0, top)
            .map(|t| (from, t))
            .chain(steps(from, to).map(|p| (p, top)))
            .chain(steps(top, 0.0).map(|t| (to, t)))
            .map(|(p, t)| cabin(p, t))
            .map(|at| at - (at - Vec3::new(0.0, at.y, 0.38)).normalize() * 0.024)
            .collect();
        matte.colour = hex(BLACK);
        matte.tube(&path, 0.015, 4);
    }
}

/// A piece of the cabin's wall.
#[derive(Clone, Copy)]
pub struct Piece {
    pub p: [f32; 2],
    pub t: [f32; 2],
}

impl Piece {
    fn at(&self, size: [usize; 2], r: f32, c: f32) -> Vec3 {
        let way = |[a, b]: [f32; 2], v: f32, steps: usize| a + (b - a) * v / (steps - 1) as f32;
        cabin(way(self.p, c, size[1]), way(self.t, r, size[0]))
    }

    fn cut(self, fold: Option<Fold>, off: impl Fn(Vec3) -> f32) -> Sheet {
        let steps = (((self.p[1] - self.p[0]) * 14.0) as usize).max(2);
        let size = [9, steps + 1];
        let middle = Vec3::new(0.0, 0.9, 0.38);
        cut(size, middle, fold, |r, c| self.at(size, r, c), off)
    }
}

/// The right door. `window` is its glass, in the same numbers as a [`Piece`].
pub fn right(cutout: &Cutout, window: Piece) -> Panel {
    let mut door = Panel::default();
    // From below its edge up to the shoulder, and on over it.
    let skin = |size: [usize; 2], r: f32, c: f32| {
        let z = FRONT_EDGE - 0.02 + (REAR_EDGE - FRONT_EDGE + 0.04) * c / (size[1] - 1) as f32;
        let k = r / (size[0] - 1) as f32;
        let low = LOW_EDGE - 0.02;
        if k < 0.7 {
            flank(z, low + (shoulder(z) - low) * k / 0.7)
        } else {
            super::skin::deck(z, (k - 0.7) / 0.3 * 0.46)
        }
    };
    let inside = Vec3::new(0.0, 0.55, 0.0);
    const FINE: [usize; 2] = [25, 33];
    let outside = |r: f32, c: f32| skin(FINE, r, c);
    door.paint
        .sheet(&cut(FINE, inside, Some(FOLD), outside, |p| cutout.skin(p)));
    // The side one sees from inside: the same shape, as far in as the edge is deep.
    // It's flat enough for a few large pieces.
    const COARSE: [usize; 2] = [11, 12];
    let within = |r: f32, c: f32| skin(COARSE, r, c);
    let card = cut(COARSE, inside, None, within, |p| {
        cutout.skin(p) - FOLD.radius
    });
    door.matte.colour = plastic(PLASTIC);
    door.matte.sheet(&card.inner(FOLD.deep));
    super::cabin::card(&mut door.matte, FOLD.deep);

    // Round the window. The frame overlaps the skin at its lower end.
    let around = Piece {
        p: [FRAME.0[0] - 0.04, FRAME.0[1] + 0.04],
        t: [0.0, 1.0],
    };
    for piece in around.without(window) {
        door.paint
            .sheet(&piece.cut(Some(FOLD), |p| cutout.frame(p)));
        let back = piece.cut(None, |p| cutout.frame(p));
        door.matte.colour = hex(BLACK);
        door.matte.sheet(&back.inner(0.02));
    }
    // The sill between the skin and the frame.
    let [from, to] = FRAME.0;
    door.matte.colour = hex(BLACK);
    door.matte.grid(2, 13, inside, |r, c| {
        let glass = cabin(from + (to - from) * c as f32 / 12.0, 0.09);
        if r == 0 {
            glass - Vec3::X * 0.012
        } else {
            let z = glass.z.clamp(FRONT_EDGE + 0.01, REAR_EDGE - 0.01);
            super::skin::deck_at(z, UNDER_GLASS + 0.01) - Vec3::Y * 0.01
        }
    });
    trim(&mut door);
    door
}

impl Piece {
    /// What's left round a hole in it: before it, behind it, under it and over it.
    pub fn without(self, hole: Piece) -> [Piece; 4] {
        let (p, t) = (hole.p, hole.t);
        [
            Piece {
                p: [self.p[0], p[0]],
                t: self.t,
            },
            Piece {
                p: [p[1], self.p[1]],
                t: self.t,
            },
            Piece {
                p,
                t: [self.t[0], t[0]],
            },
            Piece {
                p,
                t: [t[1], self.t[1]],
            },
        ]
    }
}

/// The handle outside.
fn trim(door: &mut Panel) {
    let line = |from: f32, to: f32, y: f32, out: f32| -> Vec<Vec3> {
        (0..=8)
            .map(|i| {
                let k = i as f32 / 8.0;
                // Its ends bend down to the skin.
                let ends = (4.0 * k * (1.0 - k)).sqrt();
                flank(from + (to - from) * k, y) + Vec3::X * out * ends
            })
            .collect()
    };
    let rear = REAR_EDGE - 0.06;
    door.chrome
        .tube(&line(rear - 0.15, rear, 0.68, 0.026), 0.0085, 8);
}

/// How a door is held, `side` -1 for the left one and 1 for the right.
pub fn hinge(side: f32) -> Hinge {
    let out = |z: f32, y: f32| (flank(z, y) - Vec3::X * 0.03) * Vec3::new(side, 1.0, 1.0);
    Hinge {
        at: out(FRONT_EDGE + 0.015, 0.55),
        axis: Vec3::Y * side,
        opens: 1.15,
        carries: Vec3::Z * 0.034,
        latch: out(REAR_EDGE, 0.60),
        beside: [out(-1.4, 0.60), out(1.3, 0.60)],
        springs: 0.035,
        tears: 0.15,
        middle: out((FRONT_EDGE + REAR_EDGE) / 2.0, 0.62),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_opens_outwards_clear_of_the_car() {
        for side in [-1.0, 1.0] {
            let hinge = hinge(side);
            let open = hinge.turned(hinge.opens, hinge.latch);
            assert!(open.x * side > 1.5, "{open}");
            // On the way, its rear edge never goes further in than where it was.
            for i in 0..=20 {
                let at = hinge.turned(hinge.opens * i as f32 / 20.0, hinge.latch);
                assert!(at.x * side > hinge.latch.x * side - 1e-3, "{at}");
            }
        }
    }
}
