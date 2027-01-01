//! A plain to test the car on, and ways to drive there.

#![allow(dead_code, reason = "each test uses a part of it")]

use car::{COUPE, Car, Ground, Hit, Input, Make, STEP};
use glam::Vec3;

/// An endless plain of asphalt, or a slope of it.
pub struct Plain {
    pub slope: f32,
}

impl Ground for Plain {
    fn at(&self, _x: f32, z: f32) -> Hit {
        Hit::asphalt(-z * self.slope, Vec3::new(0.0, 1.0, self.slope).normalize())
    }
}

pub const FLAT: Plain = Plain { slope: 0.0 };
pub const NONE: Input = Input {
    steer: 0.0,
    throttle: 0.0,
    brake: 0.0,
    handbrake: false,
    boost: false,
    analog: false,
    bend: 0.0,
};
pub const GO: Input = Input {
    throttle: 1.0,
    ..NONE
};
pub const STOP: Input = Input { brake: 1.0, ..NONE };

pub fn start() -> Car {
    start_in(&COUPE)
}

pub fn start_in(make: &'static Make) -> Car {
    let mut car = Car::of(make, Vec3::ZERO, Vec3::NEG_Z, Vec3::Y);
    run(&mut car, 0.5, |_, _| NONE);
    car
}

/// Rolling at this many km/h, by driving up to it.
pub fn rolling(kmh: f32) -> Car {
    rolling_in(&COUPE, kmh)
}

pub fn rolling_in(make: &'static Make, kmh: f32) -> Car {
    let mut car = start_in(make);
    for _ in 0..12_000 {
        if car.speed() * 3.6 >= kmh {
            break;
        }
        car.step(&GO, &FLAT);
    }
    run(&mut car, 0.4, |_, c| hold(c, kmh));
    car
}

pub fn hold(car: &Car, kmh: f32) -> Input {
    let off = kmh / 3.6 - car.speed();
    Input {
        throttle: (off * 0.6 + 0.25).clamp(0.0, 1.0),
        ..NONE
    }
}

/// Runs for some seconds; the closure gets the time and the car and gives the input.
pub fn run(car: &mut Car, seconds: f32, mut input: impl FnMut(f32, &Car) -> Input) {
    for i in 0..(seconds / STEP) as usize {
        let keys = input(i as f32 * STEP, car);
        car.step(&keys, &FLAT);
        assert!(
            car.pos.is_finite() && car.ang.is_finite(),
            "the physics blew up"
        );
    }
}

pub fn in_range(name: &str, value: f32, low: f32, high: f32) {
    println!("{name:<46} {value:8.2}   ({low} to {high})");
    assert!(
        (low..=high).contains(&value),
        "{name}: {value} is not in {low}..{high}"
    );
}
