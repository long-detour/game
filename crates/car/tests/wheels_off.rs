//! A wheel that came off: which crashes cost one, and how the car goes on without it.
//! `cargo test -p car --test wheels_off -- --nocapture` prints the numbers.

mod track;

use car::{COUPE, Car, Ground, Hit, Input, Make, PICKUP, RACER, STEP};
use glam::Vec3;
use track::{GO, hold, rolling_in, run};
use wreck::Wreck;

/// A plain with a tree 0.35 m thick at 0,0,-10.
struct Tree;

impl Ground for Tree {
    fn at(&self, _: f32, _: f32) -> Hit {
        Hit::asphalt(0.0, Vec3::Y)
    }
    fn solid(&self, c: Vec3, radius: f32) -> Option<(Vec3, f32)> {
        let from = Vec3::new(c.x, 0.0, c.z + 10.0);
        let depth = radius + 0.35 - from.length();
        (depth > 0.0).then(|| (from.normalize_or(Vec3::Z), depth))
    }
}

/// Into the tree, so far beside the car's middle. Which wheels are gone then?
fn into_the_tree(make: &'static Make, kmh: f32, aside: f32) -> [bool; 4] {
    let mut car = Car::of(make, Vec3::X * aside, Vec3::NEG_Z, Vec3::Y);
    car.vel = Vec3::NEG_Z * kmh / 3.6;
    let (mut wreck, keys) = (Wreck::new(), Input::default());
    for _ in 0..(2.5 / STEP) as usize {
        car.step_bending(&keys, &Tree, &mut wreck);
    }
    car.bent.lost
}

#[test]
fn a_tree_at_a_corner_costs_a_wheel_and_a_knock_does_not() {
    for make in [&COUPE, &PICKUP, &RACER] {
        for aside in [0.0, 0.3, 0.5, 0.7, 0.85] {
            let first = (4..=32)
                .map(|n| n as f32 * 5.0)
                .find(|&kmh| into_the_tree(make, kmh, aside) != [false; 4]);
            println!(
                "{} kg, tree {aside} m aside: a wheel goes from {first:?} km/h",
                make.mass
            );
            if aside >= 0.7 {
                let first = first.expect("one goes at last");
                assert!((55.0..=90.0).contains(&first));
                assert_eq!(
                    into_the_tree(make, 100.0, aside),
                    [true, false, false, false],
                    "the one at that corner, and no other"
                );
            } else {
                assert!(first.is_none_or(|kmh| kmh >= 80.0));
            }
        }
    }
}

#[test]
fn it_goes_on_without_any_one_of_them() {
    for make in [&COUPE, &PICKUP, &RACER] {
        for gone in 0..4 {
            let mut car = rolling_in(make, 80.0);
            car.bent.lost[gone] = true;
            let up = |car: &Car| (car.rot * Vec3::Y).y;
            let (mut least, mut most) = (1.0f32, 0.0f32);
            run(&mut car, 4.0, |_, c| {
                least = least.min(up(c));
                most = most.max(c.yaw_rate().abs());
                Input::default()
            });
            let (slow, aside) = (car.speed() * 3.6, car.pos.x);
            let lean = (car.rot * Vec3::X).y.to_degrees();
            run(&mut car, 12.0, |_, c| {
                least = least.min(up(c));
                if c.speed() * 3.6 > 30.0 {
                    hold(c, 30.0)
                } else {
                    GO
                }
            });
            let then = car.vel.length() * 3.6;
            println!(
                "{} kg without wheel {gone}: after 4 s {slow:.0} km/h, {aside:.1} m aside, leans {lean:.1} degrees, turned by {:.2} rad/s at most; then {then:.0} km/h",
                make.mass, most
            );
            assert!(least > 0.9, "it stays on its feet");
            assert!(then > 20.0, "it can still be driven");
            assert!(slow < 80.0, "a hub scrapes");
        }
    }
}
