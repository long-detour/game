//! A café's floor plan: what cars and people can't go through. The game draws it by the same
//! numbers. It has its own coordinates: 0 on the ground in the middle of the front, which looks
//! to +Z, at the road; +X is to the right as one looks at it from inside, out of the window.

use glam::{Vec2, vec2};

/// Half its length, and how deep it is, metres.
pub const HALF: f32 = 5.5;
pub const DEEP: f32 = 6.0;
/// Where along the front the door is.
pub const DOOR: (f32, f32) = (2.4, 3.7);
/// The counter's front, and where it ends.
pub const COUNTER: (f32, f32) = (-4.0, 2.0);
/// The middle of each table at the window.
pub const TABLES: [Vec2; 2] = [vec2(-3.7, -1.25), vec2(-0.6, -1.25)];
/// A stool each at the counter.
pub const STOOLS: [Vec2; 4] = [
    vec2(-3.9, -3.35),
    vec2(-2.5, -3.35),
    vec2(-1.1, -3.35),
    vec2(0.3, -3.35),
];

/// Everything one can't go through, as lines.
pub(crate) fn walls() -> [[Vec2; 2]; 9] {
    let (back, end) = (-DEEP, COUNTER.1);
    let table = |at: Vec2| [at - vec2(0.3, 0.0), at + vec2(0.3, 0.0)];
    [
        [vec2(-HALF, 0.0), vec2(DOOR.0, 0.0)],
        [vec2(DOOR.1, 0.0), vec2(HALF, 0.0)],
        [vec2(-HALF, 0.0), vec2(-HALF, back)],
        [vec2(HALF, 0.0), vec2(HALF, back)],
        [vec2(-HALF, back), vec2(HALF, back)],
        [vec2(-HALF, COUNTER.0), vec2(end, COUNTER.0)],
        [vec2(end, COUNTER.0), vec2(end, back)],
        table(TABLES[0]),
        table(TABLES[1]),
    ]
}
