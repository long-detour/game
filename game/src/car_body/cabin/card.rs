//! What a door has on its inner side.

use super::{LEATHER, PLASTIC, STEEL, ball, smooth};
use crate::car_body::{
    shape::{Shape, leather, plastic, steel},
    skin::flank,
};
use bevy::prelude::*;
use std::f32::consts::PI;

/// For the right door; `deep` is how far its lining lies behind its skin.
pub fn card(s: &mut Shape, deep: f32) {
    let on = |z: f32, y: f32, off: f32| flank(z, y) - Vec3::X * (deep + off);
    // The padded part, with upright pleats.
    s.colour = leather(LEATHER);
    let (from, to) = (Vec2::new(-0.44, 0.415), Vec2::new(0.39, 0.685));
    const ROWS: usize = 7;
    const COLS: usize = 45;
    s.grid(ROWS, COLS, Vec3::new(2.0, 0.5, 0.0), |r, c| {
        let k = Vec2::new(c as f32 / (COLS - 1) as f32, r as f32 / (ROWS - 1) as f32);
        // Closer together towards its edges.
        let k = Vec2::new(k.x, 0.5 - 0.5 * (PI * k.y).cos());
        let at = from + (to - from) * k;
        let edge = |v: f32, size: f32| smooth(0.0, 0.03, v.min(1.0 - v) * size);
        let size = to - from;
        let high = edge(k.x, size.x) * edge(k.y, size.y);
        let pleat = (k.x * 11.0 * PI).sin().abs();
        on(at.x, at.y, 0.002 + high * (0.008 + 0.008 * pleat))
    });
    // The armrest.
    s.colour = plastic(PLASTIC);
    let rest: Vec<Vec3> = (0..=12)
        .map(|i| on(-0.16 + 0.44 * i as f32 / 12.0, 0.575, 0.030))
        .collect();
    s.bar(&rest, 12, |i| {
        let k = (i as f32 / 6.0 - 1.0).abs();
        Vec2::new(0.036, 0.020) * crate::car_body::shape::round(k * 0.995, 6.0)
    });
    // A pocket for maps.
    let pocket: Vec<Vec3> = (0..=8)
        .map(|i| on(-0.42 + 0.50 * i as f32 / 8.0, 0.37, 0.018))
        .collect();
    s.ribbon(&pocket, 0.035, 0.012);
    // The crank for the window, and the lever that opens the door.
    s.colour = steel(STEEL);
    let hub = on(-0.27, 0.50, 0.02);
    let knob = hub + Vec3::new(-0.022, -0.055, 0.075);
    ball(s, hub, Vec3::new(0.014, 0.017, 0.017));
    s.tube(&[hub - Vec3::X * 0.014, knob + Vec3::X * 0.012], 0.0055, 8);
    s.tube(&[on(-0.33, 0.645, 0.03), on(-0.24, 0.65, 0.034)], 0.007, 8);
    s.colour = plastic(PLASTIC);
    ball(s, knob, Vec3::new(0.016, 0.010, 0.010));
}
