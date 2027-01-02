//! Where the two signs to the race track stand: one well before the side road, and a pointer across
//! from its mouth.

use super::LEAVES;
use crate::{Road, Solid};
use glam::{Vec2, Vec3};

/// How long before the side road the first stands, and how far past its middle the other.
pub const BEFORE: f32 = 200.0;
const ACROSS: f32 = 6.0;
/// Metres right of the long road's middle.
const ASIDE: f32 = 6.6;
/// How far from a board's middle its posts are, for its half width.
pub const POSTS: f32 = 0.7;
/// Half a post's thickness.
const THICK: f32 = 0.06;

/// A board on two posts.
#[derive(Clone, Copy, Debug)]
pub struct Sign {
    /// On the ground.
    pub foot: Vec3,
    /// The way the road goes there, level: its face looks back along it.
    pub way: Vec3,
    /// Half its board's width and height.
    pub half: Vec2,
    /// How high the board's middle is.
    pub high: f32,
}

/// Both, in the first round of the miles: the one before the side road, and the pointer.
pub fn signs(road: &Road) -> [Sign; 2] {
    let sign = |s: f32, half: Vec2, high: f32| {
        let fwd = road.at(s).fwd;
        Sign {
            foot: road.beside(s, ASIDE),
            way: Vec3::new(fwd.x, 0.0, fwd.z).normalize(),
            half,
            high,
        }
    };
    [
        sign(LEAVES - BEFORE, Vec2::new(1.4, 0.82), 1.95),
        sign(LEAVES + ACROSS, Vec2::new(1.3, 0.325), 1.35),
    ]
}

impl Sign {
    /// From one post to the other: nobody fits through under the board.
    pub(crate) fn solid(&self) -> Solid {
        let across = Vec3::new(-self.way.z, 0.0, self.way.x) * self.half.x * POSTS;
        Solid {
            a: self.foot - across,
            b: self.foot + across,
            radius: THICK,
            wall: false,
        }
    }
}
