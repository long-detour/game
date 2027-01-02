//! Where along the road a hitchhiker waits.

use crate::storm::chance;
use road::{HALF_WIDTH, Road};

/// Metres of road for each of them.
pub const APART: f32 = 1500.0;
/// Metres right of the road's middle where they stand.
pub const ASIDE: f32 = HALF_WIDTH + 1.2;

/// Where along the road the one of stretch `k` would like to stand.
pub fn place(k: i32) -> f32 {
    (k as f32 + 0.15 + 0.5 * chance(k as u32, 71)) * APART
}

/// The next one that is at least `room` metres past `s`.
pub fn next(s: f32, room: f32) -> i32 {
    let k = (s / APART).floor() as i32;
    (k..k + 3).find(|&k| place(k) > s + room).unwrap_or(k + 2)
}

/// Whether there's room for somebody there, and for a car beside them, seen from far enough.
pub fn suits(road: &Road, s: f32) -> bool {
    // Beside the long road's asphalt is in the middle of the race track's, and nobody hitches there.
    if road.lap().is_some() {
        return false;
    }
    let spot = road.beside(s, ASIDE);
    let edge = road.beside(s, HALF_WIDTH);
    let straight = road.at(s - 70.0).fwd.dot(road.at(s + 12.0).fwd) > 0.96;
    let mut solids = Vec::new();
    road.solids_near(spot.x, spot.z, 3.0, &mut solids);
    straight && solids.is_empty() && (spot.y - edge.y).abs() < 0.3
}
