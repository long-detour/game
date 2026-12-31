//! A lake, on its own: does the car float as a car does, and does deep water stay still water?

use car::{Car, Ground, Hit, Input, STEP};
use glam::Vec3;

/// Water `0` metres deep, everywhere.
struct Lake(f32);

impl Ground for Lake {
    fn at(&self, _x: f32, _z: f32) -> Hit {
        Hit::grass(-self.0, Vec3::Y)
    }
    fn water(&self, _x: f32, _z: f32) -> Option<f32> {
        Some(0.0)
    }
}

fn step(car: &mut Car, lake: &Lake, input: Input, seconds: f32) {
    for _ in 0..(seconds / STEP) as usize {
        car.step(&input, lake);
        assert!(car.vel.length() < 30.0, "the water throws it about");
    }
}

#[test]
fn a_puddle_slows_it_and_a_ford_can_be_driven() {
    let full = Input {
        throttle: 1.0,
        ..Input::default()
    };
    let speed = |deep: f32| {
        let lake = Lake(deep);
        let mut car = Car::new(Vec3::Y * -deep, Vec3::NEG_Z, Vec3::Y);
        step(&mut car, &lake, full, 6.0);
        println!(
            "{deep:.1} m deep: {:.1} m/s, {:.0} rpm",
            car.speed(),
            car.rpm
        );
        car.speed()
    };
    let (dry, ford) = (speed(0.1), speed(0.35));
    assert!(dry > 13.0);
    assert!((2.0..dry * 0.8).contains(&ford));
}

#[test]
fn it_floats_upright_first_and_lies_still_at_the_bottom() {
    let lake = Lake(9.0);
    let mut car = Car::new(Vec3::Y * -0.3, Vec3::NEG_Z, Vec3::Y);
    step(&mut car, &lake, Input::default(), 1.5);
    println!("after 1.5 s: {:.0} % under", car.water.under * 100.0);
    assert!((0.2..0.7).contains(&car.water.under));
    assert!((car.rot * Vec3::Y).y > 0.9);
    step(&mut car, &lake, Input::default(), 40.0);
    println!(
        "in the end {:.1} m down, {:.2} m/s",
        -car.pos.y,
        car.vel.length()
    );
    assert!(car.pos.y < -7.0 && car.vel.length() < 0.3);
}
