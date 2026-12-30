//! Tells `crates/sound` what the car does, once a frame. In the browser `web/sound.js` plays it;
//! outside a browser the game is silent.

use crate::drive::{Drive, DriveSet};
use bevy::prelude::*;
use sound::{Drive as Heard, Ground};

pub struct SoundPlugin;

impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, tell.after(DriveSet));
    }
}

fn tell(drive: Res<Drive>, mut before: Local<f32>) {
    let car = &drive.car;
    let heard = heard(car, *before);
    *before = car.felt.y;
    play(&heard);
}

/// What the car's state sounds like. `felt_before` is last frame's push up from the road.
fn heard(car: &car::Car, felt_before: f32) -> Heard {
    // Rubber starts to sing just before it lets go.
    let sliding = |a: usize, b: usize| {
        let worst = [a, b]
            .map(|i| car.wheels[i])
            .iter()
            .filter(|w| w.load > 50.0 && w.skid > 0.3)
            .fold(0.0f32, |most, w| most.max(w.slip));
        ((worst - 0.80) / 0.9).clamp(0.0, 1.0)
    };
    let load: f32 = car.wheels.iter().map(|w| w.load).sum();
    // Most of the wheels decide what the ground sounds like.
    let rough: f32 = car.wheels.iter().map(|w| w.rough).sum::<f32>() / 4.0;
    let jolt = (car.felt.y - felt_before).abs();
    Heard {
        speed: car.vel.length(),
        rpm: car.rpm,
        throttle: if car.shifting > 0.0 {
            0.0
        } else {
            car.throttle
        },
        gear: car.gear,
        slip_front: sliding(0, 1),
        slip_rear: sliding(2, 3),
        ground: match rough {
            r if r < 0.003 => Ground::Asphalt,
            r if r < 0.010 => Ground::Gravel,
            _ => Ground::Grass,
        },
        contact: (load / 9000.0).clamp(0.0, 1.0),
        bump: ((jolt - 1.2) / 8.0).max(car.thump / 6.0).clamp(0.0, 1.0),
    }
}

#[cfg(target_arch = "wasm32")]
fn play(d: &Heard) {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = longRoadSound)]
        fn long_road_sound(
            speed: f32,
            rpm: f32,
            throttle: f32,
            gear: i32,
            slip_front: f32,
            slip_rear: f32,
            ground: i32,
            contact: f32,
            bump: f32,
        );
    }
    long_road_sound(
        d.speed,
        d.rpm,
        d.throttle,
        d.gear,
        d.slip_front,
        d.slip_rear,
        d.ground as i32,
        d.contact,
        d.bump,
    );
}

#[cfg(not(target_arch = "wasm32"))]
fn play(_: &Heard) {}
