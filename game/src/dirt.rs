//! Your car gets dirty where you drive it, and clean again in the rain or in a lake. The paint shows
//! it (`look/bent_car.wesl`); from here it only hears how dirty it is, when that has changed.

use crate::{
    drive::{Drive, DriveSet},
    look::Bends,
    shot::Shot,
    world::TheRoad,
};
use bevy::{prelude::*, render::renderer::RenderQueue};
use road::Surface;

pub struct DirtPlugin;

impl Plugin for DirtPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, gather.after(DriveSet));
    }
}

/// Metres on gravel until it's covered in dust, and on grass until it's covered in mud.
const DUSTY: f32 = 260.0;
const MUDDY: f32 = 200.0;
/// Even the road has some: metres until there's as much of it as there will be, and how much.
const ROAD: (f32, f32) = (9000.0, 0.22);
/// Seconds until heavy rain has washed the dust off, and the mud.
const WASHES: [f32; 2] = [14.0, 40.0];

/// Pale dust and dark mud, each 0 to 1.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
struct Dirt {
    dust: f32,
    mud: f32,
}

impl Dirt {
    /// `far`: metres driven, `on` this; `rain` 0 to 1, for `dt` seconds.
    fn drive(&mut self, on: Surface, far: f32, rain: f32, dt: f32) {
        // Wet dust is mud.
        let wet = rain * 0.8;
        match on {
            Surface::Gravel => {
                self.dust += far / DUSTY * (1.0 - wet);
                self.mud += far / MUDDY * wet;
            }
            Surface::Grass => {
                self.dust += far / DUSTY * 0.3 * (1.0 - wet);
                self.mud += far / MUDDY * (0.5 + wet);
            }
            Surface::Asphalt => {
                if self.dust < ROAD.1 {
                    self.dust += far / ROAD.0;
                }
                self.wash(rain * dt);
            }
        }
        self.dust = self.dust.min(1.0);
        self.mud = self.mud.min(1.0);
    }

    fn wash(&mut self, seconds: f32) {
        self.dust = (self.dust - seconds / WASHES[0]).max(0.0);
        self.mud = (self.mud - seconds / WASHES[1]).max(0.0);
    }
}

fn gather(
    (drive, road, time): (Res<Drive>, Res<TheRoad>, Res<Time>),
    (bends, queue): (Res<Bends>, Res<RenderQueue>),
    shot: Option<Res<Shot>>,
    mut dirt: Local<Dirt>,
    mut life: Local<u32>,
    mut sent: Local<Option<[i32; 2]>>,
) {
    let car = &drive.car;
    if *life != drive.life {
        // Another car.
        *life = drive.life;
        *dirt = Dirt::default();
    }
    let dt = time.delta_secs().min(0.1);
    let wheel = &car.wheels[2];
    if car.water.under > 0.0 {
        dirt.wash(car.water.under * 12.0 * dt);
    } else if wheel.load > 0.0 {
        let ground = road.0.ground(wheel.contact.x, wheel.contact.z);
        let far = car.vel.length() * dt;
        dirt.drive(ground.surface, far, road.0.storm(drive.s), dt);
    }
    if let Some([dust, mud]) = shot.and_then(|shot| shot.dirt) {
        *dirt = Dirt { dust, mud };
    }
    // In steps nobody sees, so that most frames send nothing.
    let now = [dirt.dust, dirt.mud].map(|part| (part * 200.0) as i32);
    if *sent != Some(now) {
        *sent = Some(now);
        bends.soil(&queue, now.map(|part| part as f32 / 200.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gravel_dirties_it_and_rain_cleans_it() {
        let mut car = Dirt::default();
        for _ in 0..600 {
            car.drive(Surface::Gravel, 0.4, 0.0, 1.0 / 60.0);
        }
        assert!(car.dust > 0.8 && car.mud == 0.0, "{car:?}");
        for _ in 0..60 * 20 {
            car.drive(Surface::Asphalt, 0.4, 1.0, 1.0 / 60.0);
        }
        assert!(car.dust < 0.05, "{car:?}");
        let mut meadow = Dirt::default();
        for _ in 0..600 {
            meadow.drive(Surface::Grass, 0.2, 0.0, 1.0 / 60.0);
        }
        assert!(meadow.mud > 0.2 && meadow.dust < 0.3, "{meadow:?}");
    }

    #[test]
    fn a_long_drive_on_the_road_leaves_only_a_little() {
        let mut car = Dirt::default();
        for _ in 0..100_000 {
            car.drive(Surface::Asphalt, 0.4, 0.0, 1.0 / 60.0);
        }
        assert!((0.15..0.3).contains(&car.dust) && car.mud == 0.0);
    }
}
