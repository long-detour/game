//! What a gamepad's two motors do: gravel under the wheels, tyres that slide, a bump, a bush, a crash.
//! The strong motor is the slow, heavy one, the weak one buzzes. Only in a browser, by
//! `web/rumble.js`, which also has a phone buzz with it, for whoever drives with their thumbs.

use crate::{
    bushes::Brushed,
    drive::{Drive, DriveSet},
    replay::Tape,
    sound::heard,
    touch,
};
use bevy::{input::gamepad::Gamepad, prelude::*};
use sound::{Drive as Heard, Ground};

pub struct RumblePlugin;

impl Plugin for RumblePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, rumble.after(DriveSet));
    }
}

/// How hard each motor turns, 0 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Motors {
    strong: f32,
    weak: f32,
}

/// Seconds between two orders to the pad, unless there's a jolt. Each lasts a little longer than
/// that, so nothing goes on if the page stops: see `web/rumble.js`.
const EVERY: f32 = 0.08;

impl Motors {
    fn of(car: &Heard, thump: f32, brushed: f32) -> Self {
        let fast = (car.speed / 14.0).min(1.0);
        // Smooth asphalt is left alone: what's always there isn't felt any more.
        let (heavy, fine) = match car.ground {
            Ground::Asphalt => (0.0, 0.0),
            Ground::Gravel => (0.16, 0.30),
            Ground::Grass => (0.34, 0.16),
        };
        let ground = fast * car.contact;
        // The front tyres are in your hands, the rear ones you'd rather feel in the seat.
        let slides = car.slip_front.max(0.7 * car.slip_rear) * fast * car.contact;
        // Below a walking pace into something there's nothing to feel.
        let hit = ((thump - 0.5) / 7.0).clamp(0.0, 1.0);
        let strong = (heavy * ground).max(0.7 * car.bump).max(hit.sqrt());
        let weak = (fine * ground)
            .max(0.45 * slides)
            .max(0.3 * car.rub * fast)
            .max(0.8 * hit)
            .max(0.6 * brushed);
        Self { strong, weak }
    }

    /// So much harder than before that it can't wait.
    fn jolt(self, before: Self) -> bool {
        self.strong > before.strong + 0.15 || self.weak > before.weak + 0.25
    }
}

/// Is a pad in the hands, or does it lie on the desk while somebody drives with keys?
fn held(was: bool, keys: &ButtonInput<KeyCode>, pads: &Query<&Gamepad>) -> bool {
    let used = |pad: &Gamepad| {
        pad.left_stick().length() > 0.2
            || pad.right_stick().length() > 0.2
            || pad.get_pressed().next().is_some()
    };
    pads.iter().any(used) || was && keys.get_just_pressed().next().is_none()
}

fn rumble(
    (drive, tape, brushed): (Res<Drive>, Res<Tape>, Res<Brushed>),
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<&Gamepad>,
    mut in_hand: Local<bool>,
    mut last: Local<Motors>,
    (mut wait, mut before): (Local<f32>, Local<f32>),
) {
    *in_hand = held(*in_hand, &keys, &pads);
    let car = &drive.car;
    let now = Motors::of(&heard(car, *before), car.thump, brushed.0);
    *before = car.felt.y;
    *wait -= time.delta_secs();
    let yours = (*in_hand || touch::here()) && !tape.plays() && !drive.driver.autopilot;
    // In photo mode time stands still, and so do the motors.
    if !yours || time.delta_secs() == 0.0 {
        *last = Motors::default();
        return;
    }
    if *wait <= 0.0 || now.jolt(*last) {
        if now != Motors::default() {
            turn(now);
        }
        (*last, *wait) = (now, EVERY);
    }
}

#[cfg(target_arch = "wasm32")]
fn turn(motors: Motors) {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = longDetourRumble)]
        fn long_detour_rumble(strong: f32, weak: f32);
    }
    long_detour_rumble(motors.strong, motors.weak);
}

#[cfg(not(target_arch = "wasm32"))]
fn turn(_: Motors) {}

#[cfg(test)]
mod tests {
    use super::*;

    fn cruise() -> Heard {
        Heard {
            speed: 22.0,
            contact: 1.0,
            ..default()
        }
    }

    #[test]
    fn quiet_on_the_road_and_more_for_what_matters_more() {
        assert_eq!(Motors::of(&cruise(), 0.0, 0.0), Motors::default());
        let gravel = Heard {
            ground: Ground::Gravel,
            ..cruise()
        };
        let slides = Heard {
            slip_front: 1.0,
            ..cruise()
        };
        let (gravel, slides) = (Motors::of(&gravel, 0.0, 0.0), Motors::of(&slides, 0.0, 0.0));
        let tree = Motors::of(&cruise(), 12.0, 0.0);
        let bush = Motors::of(&cruise(), 0.0, 1.0);
        assert!(bush.weak > slides.weak && bush.jolt(gravel) && bush.strong == 0.0);
        println!("gravel {gravel:?}\nslides {slides:?}\ntree {tree:?}");
        assert!(slides.weak > gravel.weak && gravel.strong > 0.1);
        assert!(tree.strong == 1.0 && tree.jolt(gravel) && !gravel.jolt(gravel));
    }

    #[test]
    fn nothing_from_the_ground_in_the_air() {
        let flies = Heard {
            ground: Ground::Grass,
            contact: 0.0,
            slip_front: 1.0,
            ..cruise()
        };
        assert_eq!(Motors::of(&flies, 0.0, 0.0), Motors::default());
    }
}
