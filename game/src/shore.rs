//! How near the water is, for one's ears: `crates/sound/src/lake.rs` makes the waves and the loons.

use crate::{
    camera::MainCamera, drive::DriveSet, look::Weather, sound::Around, walk::Boat, world::TheRoad,
};
use bevy::prelude::*;
use road::Road;
use std::f32::consts::TAU;

pub struct ShorePlugin;

impl Plugin for ShorePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, listen.after(DriveSet));
    }
}

/// How far from the camera it looks for water, metres. The last one is where the waves fall silent.
const RINGS: [f32; 7] = [0.0, 5.0, 11.0, 18.0, 27.0, 38.0, 50.0];

/// Whether there is water anywhere on this ring round `p`.
fn wet(road: &Road, water: f32, p: Vec3, ring: f32) -> bool {
    (0..10).any(|k| {
        let (sin, cos) = (k as f32 / 10.0 * TAU).sin_cos();
        road.height(p.x + ring * cos, p.z + ring * sin) < water
    })
}

/// 1 at the water, 0 out of earshot.
fn loud(metres: f32) -> f32 {
    (1.0 - metres / RINGS[RINGS.len() - 1]).max(0.0).powi(2)
}

/// One ring a frame, from the inside out.
fn listen(
    road: Res<TheRoad>,
    weather: Res<Weather>,
    camera: Single<&Transform, With<MainCamera>>,
    boat: Res<Boat>,
    mut around: ResMut<Around>,
    mut next: Local<usize>,
) {
    around.now.night = weather.night;
    let p = camera.translation;
    let water = road.0.placed(road.0.index_of(p.z)).water();
    let Some(water) = water else {
        (around.now.shore, *next) = (0.0, 0);
        return;
    };
    let ring = RINGS[*next];
    if wet(&road.0, water, p, ring) {
        // Out in the boat only its own planks are lapped at.
        let most = if boat.aboard { 0.55 } else { 1.0 };
        around.now.shore = loud(ring.hypot(p.y - water - 1.6)) * most;
        *next = 0;
    } else if *next + 1 == RINGS.len() {
        (around.now.shore, *next) = (0.0, 0);
    } else {
        *next += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How loud the lake is at a place, once every ring has had its turn.
    fn at(road: &Road, p: Vec3) -> f32 {
        let Some(water) = road.placed(road.index_of(p.z)).water() else {
            return 0.0;
        };
        let ring = RINGS.into_iter().find(|&ring| wet(road, water, p, ring));
        ring.map_or(0.0, |ring| loud(ring.hypot(p.y - water - 1.6)))
    }

    #[test]
    fn loud_at_the_boat_and_silent_on_the_hill() {
        let road = Road::default();
        let mut shores = 0;
        for mile in 0..road.len() as i64 {
            let Some((boat, away)) = crate::walk::shore(&road, mile) else {
                continue;
            };
            shores += 1;
            assert!(at(&road, boat + Vec3::Y * 1.6) > 0.9);
            let back = boat - away * 20.0;
            let eyes = back.with_y(road.height(back.x, back.z) + 1.6);
            let there = at(&road, eyes);
            println!("mile {}: {there:.2} at 20 m from the boat", mile + 1);
            assert!((0.1..0.9).contains(&there));
            // The mile's sign, far from any water.
            assert!(at(&road, road.beside(mile as f32 * road::MILE + 30.0, 6.0)) < 0.05);
        }
        assert!(shores >= 2);
    }
}
