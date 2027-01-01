//! Crashes of the real car, in numbers: how it folds, what that does to its driving, and that the
//! same crash leaves the same wreck. `cargo test -p car --test crashes -- --nocapture` prints them.

use car::{Car, Ground, Hit, Input, STEP, crash};
use glam::{Quat, Vec3};
use std::time::Instant;
use wreck::Wreck;

const NONE: Input = Input {
    steer: 0.0,
    throttle: 0.0,
    brake: 0.0,
    handbrake: false,
    boost: false,
    analog: false,
    bend: 0.0,
};
const GO: Input = Input {
    throttle: 1.0,
    ..NONE
};

/// A plain with a tree at 0,0,-10 or a rail along x = 3.
struct Yard {
    tree: bool,
    rail: bool,
}

const TREE: Yard = Yard {
    tree: true,
    rail: false,
};
const RAIL: Yard = Yard {
    tree: false,
    rail: true,
};
const PLAIN: Yard = Yard {
    tree: false,
    rail: false,
};

impl Ground for Yard {
    fn at(&self, _: f32, _: f32) -> Hit {
        Hit::asphalt(0.0, Vec3::Y)
    }
    fn solid(&self, c: Vec3, radius: f32) -> Option<(Vec3, f32)> {
        if self.tree {
            let from = Vec3::new(c.x, 0.0, c.z + 10.0);
            let depth = radius + 0.35 - from.length();
            return (depth > 0.0).then(|| (from.normalize_or(Vec3::Z), depth));
        }
        let depth = radius + 0.12 - (3.0 - c.x).abs();
        (self.rail && depth > 0.0).then(|| (Vec3::X * (c.x - 3.0).signum(), depth))
    }
}

/// Going at this many km/h, turned to its right by some degrees.
fn going(kmh: f32, at: Vec3, right: f32) -> Car {
    let way = Quat::from_rotation_y(-right.to_radians()) * Vec3::NEG_Z;
    let mut car = Car::new(at, way, Vec3::Y);
    car.vel = way * kmh / 3.6;
    for wheel in &mut car.wheels {
        wheel.spin = kmh / 3.6 / car::WHEEL_RADIUS;
    }
    car
}

fn run(car: &mut Car, wreck: &mut Wreck, yard: &Yard, seconds: f32, keys: Input) -> f32 {
    let mut slowest = 0.0f32;
    for _ in 0..(seconds / STEP) as usize {
        let start = Instant::now();
        car.step_bending(&keys, yard, wreck);
        slowest = slowest.max(start.elapsed().as_secs_f32() * 1e3);
        assert!(
            car.pos.is_finite() && car.pos.y > 0.2 && car.pos.y < 1.5,
            "{}",
            car.pos
        );
        assert!(car.ang.length() < 25.0, "spins at {}", car.ang);
    }
    slowest
}

fn nose(w: &Wreck) -> f32 {
    most(w, Wreck::LOW.z)
}
fn most(w: &Wreck, z: f32) -> f32 {
    (0..9)
        .map(|i| {
            w.moved_at(Vec3::new(i as f32 * 0.19 - 0.76, 0.56, z))
                .length()
        })
        .fold(0.0, f32::max)
}

fn say(name: &str, car: &Car, w: &Wreck, slowest: f32) {
    println!(
        "{name}: nose {:.2} m, windscreen {:.3}, seats {:.3}, tail {:.2}, {:.0} kJ in the metal, now {:.1} km/h at {:.1} {:.1}, slowest step {slowest:.3} ms, awake {}\n   {:.3?}",
        nose(w),
        most(w, -0.6),
        most(w, 0.05),
        most(w, Wreck::HIGH.z),
        w.taken / 1e3,
        car.speed() * 3.6,
        car.pos.x,
        car.pos.z,
        w.awake(),
        car.bent
    );
}

#[test]
fn into_a_tree() {
    let mut last = 0.0;
    for kmh in [4.0, 10.0, 20.0, 50.0, 90.0, 150.0, 200.0] {
        for aside in [0.0, 0.5] {
            let (mut car, mut w) = (going(kmh, Vec3::X * aside, 0.0), Wreck::new());
            let slowest = run(&mut car, &mut w, &TREE, 2.0 + 8.0 / kmh * 3.6, NONE);
            say(
                &format!("tree at {kmh} km/h, {aside} m aside"),
                &car,
                &w,
                slowest,
            );
            let (deep, screen) = (nose(&w), most(&w, -0.6));
            assert!(deep < 1.45 && screen < 0.35, "the cabin stays whole");
            assert!(most(&w, 0.05) < 0.02, "the seats stay where they are");
            assert!(most(&w, Wreck::HIGH.z) < 0.02, "nothing hit the tail");
            assert!(car.speed() < 8.0, "a tree stops a car");
            assert!(!w.awake(), "at rest it costs nothing");
            if kmh <= 10.0 {
                assert!(deep < 0.06, "a slow knock is a scratch");
            }
            if kmh == 50.0 {
                assert!(deep > 0.3, "the front folds");
                assert!(screen < 0.05, "but not the cabin");
            }
            // Off the middle, a fast car glances off; and past this there is nothing left to fold.
            if aside == 0.0 && kmh <= 150.0 {
                assert!(deep >= last, "harder folds more");
                last = deep;
            }
        }
    }
}

#[test]
fn the_same_crash_leaves_the_same_wreck() {
    let wreck = || {
        let (mut car, mut w) = (going(70.0, Vec3::X * 0.3, 5.0), Wreck::new());
        run(&mut car, &mut w, &TREE, 3.0, NONE);
        (car.pos, car.rot, *w.moved())
    };
    assert_eq!(wreck(), wreck());
}

#[test]
fn along_the_rail() {
    for (kmh, angle) in [(80.0, 4.0), (80.0, 12.0), (80.0, 30.0)] {
        let (mut car, mut w) = (going(kmh, Vec3::ZERO, angle), Wreck::new());
        let slowest = run(&mut car, &mut w, &RAIL, 4.0, NONE);
        say(
            &format!("rail at {kmh} km/h, {angle} degrees"),
            &car,
            &w,
            slowest,
        );
        let side = w.moved().iter().map(|m| m.length()).fold(0.0, f32::max);
        match angle {
            4.0 => assert!(side < 0.03 && car.speed() > 18.0, "it only scrapes"),
            12.0 => assert!(side < 0.15 && car.speed() > 10.0, "a dent, and on it goes"),
            _ => assert!(side > 0.15, "that's a crash"),
        }
        assert!(car.pos.x < 3.0, "nobody gets through a rail");
    }
}

#[test]
fn into_each_other() {
    for kmh in [10.0, 30.0, 60.0, 100.0] {
        let (mut a, mut wa) = (going(kmh, Vec3::Z * 8.0, 0.0), Wreck::new());
        let (mut b, mut wb) = (going(0.0, Vec3::X * 0.3, 0.0), Wreck::new());
        for _ in 0..360 {
            a.step_bending(&NONE, &PLAIN, &mut wa);
            b.step_bending(&NONE, &PLAIN, &mut wb);
            crash((&mut a, &mut wa), (&mut b, &mut wb));
        }
        say(
            &format!("{kmh} km/h into the back of another"),
            &a,
            &wa,
            0.0,
        );
        say("   the other", &b, &wb, 0.0);
        let (front, tail) = (nose(&wa), most(&wb, Wreck::HIGH.z));
        assert!(nose(&wb) < 0.02, "its front was never touched");
        if kmh == 10.0 {
            assert!(front.max(tail) < 0.06, "a slow knock is a scratch");
        }
        if kmh == 60.0 {
            assert!(front > 0.08 && tail > 0.08, "both fold");
        }
        assert!((a.speed() - b.speed()).abs() < 3.0, "they share the speed");
    }
}

/// Exactly in line, nearly, half beside each other, and a little turned: never through each other.
#[test]
fn nobody_slips_past() {
    for (aside, turned) in [(0.0, 0.0), (0.02, 0.0), (0.1, 3.0), (0.3, -4.0), (0.8, 0.0)] {
        let (mut a, mut wa) = (going(60.0, Vec3::Z * 8.0, turned), Wreck::new());
        let (mut b, mut wb) = (going(0.0, Vec3::X * aside, 0.0), Wreck::new());
        let mut nearest = f32::MAX;
        for _ in 0..360 {
            a.step_bending(&NONE, &PLAIN, &mut wa);
            b.step_bending(&NONE, &PLAIN, &mut wb);
            crash((&mut a, &mut wa), (&mut b, &mut wb));
            nearest = nearest.min(a.pos.distance(b.pos));
        }
        say(&format!("{aside} m aside, {turned} degrees"), &a, &wa, 0.0);
        say("   the other", &b, &wb, 0.0);
        println!("   {nearest:.2} m between their middles at the nearest");
        assert!(most(&wa, 0.05) < 0.05, "the seats stay where they are");
        assert!(nearest > 2.8, "one went through the other");
    }
}

#[test]
fn a_wreck_still_drives() {
    let (mut car, mut w) = (going(45.0, Vec3::X * 0.5, 0.0), Wreck::new());
    run(&mut car, &mut w, &TREE, 2.0, NONE);
    let (from, before) = (car.pos, car.forward());
    run(&mut car, &mut w, &PLAIN, 6.0, GO);
    println!(
        "a wreck drives {:.0} m in 6 s, to {:.0} km/h, and turns by {:.0} degrees",
        car.pos.distance(from),
        car.speed() * 3.6,
        before.angle_between(car.forward()).to_degrees()
    );
    assert!(car.pos.distance(from) > 40.0, "it still gets home");
}

/// What a step costs, whole and in the moment of the crash. The same crash again and again, and the
/// quickest of each step: what the computer does besides drops out.
#[test]
fn costs_next_to_nothing() {
    // Leaning on the tree it may creep for some seconds: of 96 crashes the longest took 7.3.
    let mut steps = [f32::MAX; 1000];
    for _ in 0..12 {
        let (mut car, mut w) = (going(90.0, Vec3::Z * 5.0, 0.0), Wreck::new());
        for quickest in &mut steps {
            let start = Instant::now();
            car.step_bending(&NONE, &TREE, &mut w);
            *quickest = quickest.min(start.elapsed().as_secs_f32() * 1e3);
        }
    }
    let dearest = steps.iter().copied().fold(0.0, f32::max);
    let (whole, settled) = (steps[5], steps[999]);
    println!(
        "a step takes {whole:.4} ms, {dearest:.3} at worst in the crash, {settled:.4} settled"
    );
    assert!(settled < dearest * 0.5, "a wreck at rest costs nothing");
    assert!(dearest < 2.0, "a crash may not cost a frame");
}

/// A corner that's pushed in rubs on its own tyre; a nose folded in the middle on none.
#[test]
fn a_wing_rubs_on_its_tyre() {
    let rubs = |name: &str, right: f32, kmh: f32, degrees: f32, yard: &Yard| {
        let mut w = Wreck::new();
        let mut car = going(kmh, Vec3::X * right, degrees);
        run(&mut car, &mut w, yard, 5.0, NONE);
        println!("{name}: rubs {:.0?} Nm", car.bent.rub);
        car.bent.rub
    };
    assert_eq!(rubs("tree, the middle", 0.0, 50.0, 0.0, &TREE), [0.0; 4]);
    assert_eq!(rubs("rail, a graze", 0.0, 80.0, 6.0, &RAIL), [0.0; 4]);
    let some = rubs("tree, the left wing", 0.5, 50.0, 0.0, &TREE);
    let much = rubs("tree, the left corner", 0.8, 50.0, 0.0, &TREE);
    assert!(some[0] > 10.0 && much[0] > 2.0 * some[0] && some[1] == 0.0);
    assert!(rubs("rail, steeply", 0.0, 80.0, 45.0, &RAIL)[1] > 100.0);
}
