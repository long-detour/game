//! The roads by which small things grow, in stretches of a few metres: the long road where the trip
//! begins, and all of the side road, if this world has one.

use super::slab::side;
use bevy::prelude::*;
use road::{Road, Way};

/// Metres of road in a stretch.
pub const STRETCH: f32 = 8.0;
/// The long road only has them where the trip begins, for now.
const UNTIL: f32 = 800.0;
/// The side road's stretches are counted from here.
const SIDE: i32 = 1_000_000;
/// Where they begin on it, past the long road's own verge, and how long before its end they stop.
const MOUTH: f32 = 30.0;
const GATE: f32 = 12.0;
/// Nobody further from the side road than this sees what grows by it.
const AWAY: f32 = 130.0;

/// Where the eye is, along each road.
pub struct Eye {
    long: f32,
    side: Option<f32>,
}

impl Eye {
    pub fn new(road: &Road, eye: Vec3) -> Self {
        let side = road.side_length().and_then(|_| {
            let from = side::round(road, eye.z);
            let (s, lateral) = road.nearest_on(Way::Side, eye.x - from.x, eye.z - from.z);
            (lateral.abs() < AWAY).then_some(s)
        });
        Self {
            long: road.nearest(eye.x, eye.z).0,
            side,
        }
    }

    /// How far along its road a stretch's middle is from the eye.
    pub fn off(&self, stretch: i32) -> f32 {
        let (here, stretch) = if on_side(stretch) {
            (self.side, stretch - SIDE)
        } else {
            (Some(self.long), stretch)
        };
        let middle = (stretch as f32 + 0.5) * STRETCH;
        here.map_or(f32::MAX, |here| (middle - here).abs())
    }

    /// The stretches less than `far` from it that have something.
    pub fn around(&self, road: &Road, far: f32) -> impl Iterator<Item = i32> + use<> {
        let cells = |here: f32, from: f32, to: f32| {
            let cell = |s: f32| (s / STRETCH).floor() as i32;
            cell((here - far).max(from))..=cell((here + far).min(to))
        };
        let side = self.side.zip(road.side_length());
        let side = side.map(|(here, long)| cells(here, MOUTH, long - GATE));
        cells(self.long, 0.0, UNTIL).chain(side.into_iter().flatten().map(|i| i + SIDE))
    }
}

pub fn on_side(stretch: i32) -> bool {
    stretch >= SIDE / 2
}

/// A place by the road a stretch belongs to: so much of the stretch along, and metres to the right of
/// the middle of a road as wide as the long one. `near` is anywhere in the same round of the miles.
pub fn beside(road: &Road, stretch: i32, along: f32, out: f32, near: f32) -> Vec3 {
    if !on_side(stretch) {
        return road.beside((stretch as f32 + along) * STRETCH, out);
    }
    let s = ((stretch - SIDE) as f32 + along) * STRETCH;
    let frame = road.on(Way::Side, s);
    let narrower = (road::HALF_WIDTH - frame.half_width) * out.signum();
    let p = side::round(road, near) + frame.pos + frame.right * (out - narrower);
    p.with_y(road.height(p.x, p.z))
}

/// Whether the grass is kept short there.
pub fn mown(road: &Road, stretch: i32) -> bool {
    !on_side(stretch) && road.mown((stretch as f32 + 0.5) * STRETCH)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_road_has_its_own_stretches() {
        let world = Road::world();
        let at = world.on(Way::Side, 700.0).pos;
        let eye = Eye::new(&world, at);
        let all: Vec<i32> = eye.around(&world, 60.0).collect();
        assert!((14..18).contains(&all.len()), "{}", all.len());
        for &stretch in &all {
            assert!(on_side(stretch) && eye.off(stretch) < 70.0);
            let p = beside(&world, stretch, 0.5, 10.0, at.z);
            let lateral = world.nearest_on(Way::Side, p.x, p.z).1;
            assert!((lateral - 9.5).abs() < 0.3, "{lateral}");
        }
        // Where the trip begins there's only the long road, and without the side road always.
        for road in [&world, &Road::default()] {
            let eye = Eye::new(road, road.at(100.0).pos);
            assert!(eye.around(road, 60.0).all(|i| !on_side(i)));
            assert_eq!(eye.around(road, 60.0).count(), 16);
        }
    }
}
