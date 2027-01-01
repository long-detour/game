//! What a breath of steam looks like: torn into wisps, where a cloud of dust is a soft ball.

use bevy::prelude::*;

/// Of its texture, in pixels.
pub const SIZE: u32 = 64;

/// The same number from 0 to 1 for the same place.
fn dice(x: i32, y: i32) -> f32 {
    let n = (x as u32)
        .wrapping_mul(374_761_393)
        .wrapping_add((y as u32).wrapping_mul(668_265_263));
    let n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    ((n ^ (n >> 16)) >> 16) as f32 / 65_535.0
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Hills and hollows one unit apart, from 0 to 1.
fn noise(p: Vec2) -> f32 {
    let (cell, part) = (p.floor(), p - p.floor());
    let (x, y) = (cell.x as i32, cell.y as i32);
    let t = smooth(part.x);
    let low = dice(x, y).lerp(dice(x + 1, y), t);
    let high = dice(x, y + 1).lerp(dice(x + 1, y + 1), t);
    low.lerp(high, smooth(part.y))
}

/// How dense it is here, from 0 to 1. Its middle is at 0, its edge at 1.
fn dense(p: Vec2) -> f32 {
    // Air that swirls draws the hills out into threads.
    let swirl = Vec2::new(
        noise(p * 1.7 + Vec2::new(73.0, 67.0)),
        noise(p * 1.7 + Vec2::new(85.0, 78.0)),
    ) - 0.5;
    let q = p + swirl * 0.9;
    let torn = noise(q * 2.2 + 69.0) * 0.60
        + noise(q * 4.6 + Vec2::new(94.0, 66.0)) * 0.28
        + noise(q * 9.0 + Vec2::new(75.0, 104.0)) * 0.12;
    (smooth(1.0 - p.length()) * 1.5).min(1.0) * smooth((torn - 0.30) / 0.42)
}

/// White everywhere, and as clear as the wisps leave it.
pub fn pixels() -> Vec<u8> {
    (0..SIZE * SIZE)
        .flat_map(|i| {
            let at = Vec2::new((i % SIZE) as f32, (i / SIZE) as f32) + 0.5;
            let alpha = dense(at / SIZE as f32 * 2.0 - 1.0);
            [255, 255, 255, (alpha * 255.0) as u8]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_breath_is_torn_and_ends_before_its_edge() {
        let alpha: Vec<u8> = pixels().into_iter().skip(3).step_by(4).collect();
        let size = SIZE as usize;
        assert!((0..size).all(|i| alpha[i] < 8 && alpha[i * size] < 8));
        let middle = |i: &usize| {
            let (x, y) = (i % size, i / size);
            x.abs_diff(size / 2) < 16 && y.abs_diff(size / 2) < 16
        };
        let inside = || (0..size * size).filter(middle).map(|i| alpha[i]);
        assert!(inside().any(|a| a > 200) && inside().any(|a| a < 40));
    }
}
