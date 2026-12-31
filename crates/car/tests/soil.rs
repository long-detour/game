//! What the verge leaves on the tyres, and what that does on the road.
//! `cargo test -p car --test soil -- --nocapture` prints it.

mod track;

use car::{Car, Ground, Hit};
use glam::Vec3;
use track::{FLAT, NONE, STOP, hold, in_range, rolling, run};

struct Meadow;
impl Ground for Meadow {
    fn at(&self, _x: f32, _z: f32) -> Hit {
        Hit::grass(0.0, Vec3::Y)
    }
}

fn soil(car: &Car) -> f32 {
    car.wheels.iter().map(|wheel| wheel.soil).sum::<f32>() / 4.0
}

/// Metres to stand still from here.
fn stops(mut car: Car) -> f32 {
    let from = car.pos;
    // Not longer: the brake is the reverse as well.
    while car.speed() > 0.3 {
        car.step(&STOP, &FLAT);
    }
    car.pos.distance(from)
}

#[test]
fn the_verge_sticks_and_comes_off() {
    let mut car = rolling(80.0);
    assert_eq!(soil(&car), 0.0, "the road alone leaves nothing");
    let from = car.pos;
    while car.pos.distance(from) < 20.0 {
        car.step(&NONE, &Meadow);
    }
    in_range(
        "soil on the tyres after 20 m of grass",
        soil(&car),
        0.85,
        1.0,
    );

    // The same car at the same speed, with clean tyres.
    let mut clean = car;
    clean.wheels.iter_mut().for_each(|wheel| wheel.soil = 0.0);
    let longer = stops(car) / stops(clean);
    in_range("  braking takes so many times as far", longer, 1.03, 1.2);

    let kmh = car.speed() * 3.6;
    let from = car.pos;
    while car.pos.distance(from) < 25.0 {
        car.step(&hold(&car, kmh), &FLAT);
    }
    in_range("  left after 25 m of road", soil(&car), 0.15, 0.45);
    run(&mut car, 5.0, |_, c| hold(c, kmh));
    assert_eq!(soil(&car), 0.0, "it all comes off");
}
