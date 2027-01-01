//! The mirrors on the coupe's doors.

use super::shape::Shape;
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

/// A wing mirror: a round-cornered shell with its glass a little way in.
pub fn mirror(chrome: &mut Shape, at: Vec3, flip: Vec3) {
    const SIZE: Vec3 = Vec3::new(0.082, 0.052, 0.058);
    // Round the glass: nearly a box, flat at the back.
    let edge = |c: usize| {
        let (sin, cos) = (TAU * (c % 32) as f32 / 32.0).sin_cos();
        let round = |v: f32| v.signum() * v.abs().powf(0.55);
        Vec2::new(round(cos), round(sin))
    };
    let shell = |k: f32, c: usize| {
        let (sin, cos) = (k * PI / 2.0).sin_cos();
        (edge(c) * sin).extend(-cos)
    };
    chrome.grid(9, 33, at * flip, |r, c| {
        (at + shell(r as f32 / 8.0, c) * SIZE) * flip
    });
    chrome.grid(3, 33, (at - Vec3::Z) * flip, |r, c| {
        let (out, back) = [(1.0, 0.0), (0.93, 0.002), (0.90, -0.006)][r];
        (at + (edge(c) * out).extend(0.0) * SIZE + Vec3::Z * back) * flip
    });
    chrome.grid(2, 33, (at - Vec3::Z) * flip, |r, c| {
        (at + (edge(c) * 0.90 * r as f32).extend(0.0) * SIZE - Vec3::Z * 0.006) * flip
    });
}
