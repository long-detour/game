//! The crashes that `?crash=` asks for: they happen, they are what they say, and always the same.

use car::{Car, Make, STEP};
use robot::{
    Track,
    crash::{Crash, Kind},
};

/// How it went, and how hard and how soon it hit.
fn crash(track: &Track, kind: Kind, make: &'static Make) -> (Car, f32, f32) {
    let mut crash = Crash::find(kind, &track.0, 300.0).expect("nowhere to crash");
    let mut car = crash.car(&track.0, make);
    let (mut hit, mut when) = (0.0f32, f32::MAX);
    for i in 0..(7.0 / STEP) as usize {
        let input = crash.drive(&car);
        car.step(&input, track);
        hit = hit.max(car.thump);
        if car.thump > 1.0 {
            when = when.min(i as f32 * STEP);
        }
    }
    println!(
        "{kind:?} from {:.0} m to {:.0} m: {hit:.1} m/s after {when:.2} s, then {:.1} m/s",
        crash.from,
        crash.to,
        car.vel.length()
    );
    (car, hit, when)
}

#[test]
fn a_tree_and_a_rail() {
    let track = Track::default();
    for (kind, hard) in [(Kind::Tree, 10.5..15.0), (Kind::Rail, 1.5..6.0)] {
        let (car, hit, when) = crash(&track, kind, &car::COUPE);
        assert!(hard.contains(&hit), "{kind:?}: hit at {hit:.1} m/s");
        assert!((2.5..4.5).contains(&when), "{kind:?}: after {when:.1} s");
        assert_eq!(
            crash(&track, kind, &car::COUPE).0.pos,
            car.pos,
            "another crash"
        );
    }
}

#[test]
fn every_car_meets_the_tree_with_its_middle() {
    let track = Track::default();
    for make in [&car::COUPE, &car::PICKUP, &car::RACER] {
        let (car, hit, _) = crash(&track, Kind::Tree, make);
        assert!(hit > 9.0, "it only grazed it, at {hit:.1} m/s");
        assert!(car.vel.length() < 4.0, "it went on past it");
    }
}

#[test]
fn room_for_a_car_in_the_way() {
    let track = Track::default();
    // The second is in the storm, where the speed check has it.
    for from in [300.0, 3700.0] {
        let crash = Crash::find(Kind::Car, &track.0, from).expect("nowhere to crash");
        println!("a car stands at {:.0} m", crash.to);
        assert!((50.0..60.0).contains(&(crash.to - crash.from)));
        assert!(crash.to < from + 500.0, "far from where it was asked for");
    }
}

#[test]
fn cones_cost_the_car_nothing() {
    let track = Track::default();
    // Wherever it's asked for: one row on the lap is enough.
    for from in [0.0, 1800.0, 5000.0] {
        assert!(Crash::find(Kind::Cones, &track.0, from).is_some());
    }
    let mut crash = Crash::find(Kind::Cones, &track.0, 300.0).expect("no cones anywhere");
    let mut car = crash.car(&track.0, &car::COUPE);
    let way = car.forward();
    let start = car.pos;
    for _ in 0..(6.0 / STEP) as usize {
        let input = crash.drive(&car);
        car.step(&input, &track);
        if track.0.nearest(car.pos.x, car.pos.z).0 < crash.to + 45.0 {
            let aside = (car.pos - start).cross(way).y;
            assert!(aside.abs() < 0.6, "{aside:.1} m beside the row");
        }
        assert!(car.thump < 1.0, "it hit something hard");
    }
    let far = (car.pos - start).dot(way);
    println!("cones at {:.0} m, {far:.0} m on after 6 s", crash.to);
    assert!(far > crash.to - crash.from + 20.0);
}

#[test]
fn a_bush_and_then_it_stops() {
    let track = Track::default();
    let mut crash = Crash::find(Kind::Bush, &track.0, 0.0).expect("no bush to drive through");
    let mut car = crash.car(&track.0, &car::COUPE);
    for _ in 0..(8.0 / STEP) as usize {
        let input = crash.drive(&car);
        car.step(&input, &track);
        assert!(car.thump < 1.0, "it hit something hard");
    }
    println!("a bush at {:.0} m, then {:.1} m/s", crash.to, car.speed());
    assert!(car.speed().abs() < 1.0);
}

#[test]
fn into_the_lake_it_floats_and_then_goes_down_by_the_nose() {
    let track = Track::default();
    let mut crash = Crash::find(Kind::Lake, &track.0, 0.0).expect("no way down to a lake");
    let mut car = crash.car(&track.0, &car::COUPE);
    println!("into the lake at {:.0} m", crash.to);
    let (mut wet, mut sunk) = (None, None);
    for i in 0..(30.0 / STEP) as usize {
        let input = crash.drive(&car);
        car.step(&input, &track);
        let now = i as f32 * STEP;
        if car.water.under > 0.0 {
            wet.get_or_insert(now);
        }
        // The roof.
        if car.water.under > 0.98 {
            sunk.get_or_insert(now);
        }
        if i % 60 == 0 {
            println!(
                "{now:4.1} s {:5.1} m/s, {:3.0} % under, {:5.2} m, nose {:4.0} degrees, engine {:.0}",
                car.vel.length(),
                car.water.under * 100.0,
                car.pos.y - car.water.level,
                car.forward().y.asin().to_degrees(),
                car.rpm
            );
        }
        assert!(car.pos.is_finite() && car.vel.length() < 30.0);
        if sunk.is_some_and(|at| now > at + 2.0) {
            break;
        }
    }
    let (wet, sunk) = (wet.expect("never got wet"), sunk.expect("never sank"));
    println!(
        "in the water after {wet:.1} s, under it {:.1} s later",
        sunk - wet
    );
    assert!((3.0..14.0).contains(&(sunk - wet)));
    assert!(car.forward().y < 0.0, "down by the nose");
    assert!(car.rpm < 100.0, "the engine is still on");
}
