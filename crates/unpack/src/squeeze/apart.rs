//! The fifth way: colours on a line of their own, with four steps, and alpha between two ends of its own.

use super::{Block, Texel, dot, less, line};

/// How far along each step is.
const STEPS: [f32; 4] = [0.0, 21.0 / 64.0, 43.0 / 64.0, 1.0];

/// The block, and how far off it is.
pub(super) fn squeezed(block: &Block) -> (u128, f32) {
    let colours = block.map(|[r, g, b, _]| [r, g, b, 0.0]);
    let alphas = block.map(|texel| [0.0, 0.0, 0.0, texel[3]]);
    let (ends, steps, missed) = fitted(&colours, |v| f32::from(seven(v) << 1 | seven(v) >> 6));
    let (alpha, heights, misses) = fitted(&alphas, |v| (v + 0.5).clamp(0.0, 255.0).floor());
    let mut bits = 1u128 << 5;
    let mut at = 8;
    let mut put = |value: u8, many: u32| {
        bits |= u128::from(value) << at;
        at += many;
    };
    let (ends, steps) = turned(ends, steps);
    let (alpha, heights) = turned(alpha, heights);
    for c in 0..3 {
        for end in ends {
            put(end[c] as u8 >> 1, 7);
        }
    }
    for end in alpha {
        put(end[3] as u8, 8);
    }
    for steps in [steps, heights] {
        for (i, step) in steps.into_iter().enumerate() {
            put(step, if i == 0 { 1 } else { 2 });
        }
    }
    (bits, missed + misses)
}

/// In seven bits. The card puts the first of them behind the others to have eight.
fn seven(v: f32) -> u8 {
    (v * (127.0 / 255.0) + 0.5).clamp(0.0, 127.0) as u8
}

/// The best line, its ends as they can be stored, with each texel's step and how far off all are.
fn fitted(block: &Block, stored: impl Fn(f32) -> f32) -> ([Texel; 2], [u8; 16], f32) {
    let store = |ends: [Texel; 2]| ends.map(|end| end.map(&stored));
    let (from, to) = line(block);
    let mut ends = store([from, to]);
    let (mut steps, mut missed) = nearest(block, ends);
    for _ in 0..2 {
        let better = store(super::fitted(block, &steps, &STEPS));
        let (closer, misses) = nearest(block, better);
        if misses >= missed {
            break;
        }
        (ends, steps, missed) = (better, closer, misses);
    }
    (ends, steps, missed)
}

fn nearest(block: &Block, [from, to]: [Texel; 2]) -> ([u8; 16], f32) {
    let way = less(to, from);
    let long = dot(way, way);
    let scale = 1.0 / long.max(1e-6);
    let mut missed = 0.0;
    let steps = block.map(|texel| {
        let off = less(texel, from);
        let along = dot(off, way) * scale;
        let step = (along * 3.0 + 0.5).clamp(0.0, 3.0) as u8;
        let beside = along - STEPS[step as usize];
        missed += dot(off, off) - along * along * long + beside * beside * long;
        step
    });
    (steps, missed)
}

/// The first step has one bit less: if it needs it, the line is turned round.
fn turned([from, to]: [Texel; 2], steps: [u8; 16]) -> ([Texel; 2], [u8; 16]) {
    if steps[0] > 1 {
        ([to, from], steps.map(|step| 3 - step))
    } else {
        ([from, to], steps)
    }
}

/// What the card makes of a block, read by `get(at, many)`.
#[cfg(test)]
pub(super) fn drawn(get: impl Fn(u32, u32) -> i32) -> [[u8; 4]; 16] {
    assert_eq!(get(6, 2), 0, "alpha is where it belongs");
    let end = |c: u32, e: u32| {
        if c == 3 {
            return get(50 + e * 8, 8);
        }
        let seven = get(8 + c * 14 + e * 7, 7);
        seven << 1 | seven >> 6
    };
    let step = |from: u32, i: u32| {
        let step = if i == 0 {
            get(from, 1)
        } else {
            get(from + i * 2 - 1, 2)
        };
        [0, 21, 43, 64][step as usize]
    };
    std::array::from_fn(|i| {
        std::array::from_fn(|c| {
            let t = step(if c == 3 { 97 } else { 66 }, i as u32);
            let c = c as u32;
            (((64 - t) * end(c, 0) + t * end(c, 1) + 32) >> 6) as u8
        })
    })
}
