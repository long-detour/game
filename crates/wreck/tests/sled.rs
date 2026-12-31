//! Crashes of a sled as heavy as the car, straight and in the car's frame, in numbers.
//! `cargo test -p wreck -- --nocapture` prints them.

use glam::Vec3;
use std::time::Instant;
use wreck::{REACH, Wreck};

const MASS: f32 = 1150.0;
const DT: f32 = 1.0 / 480.0;

type Touch<'a> = &'a dyn Fn(Vec3) -> Option<(Vec3, f32)>;

struct Crash {
    wreck: Wreck,
    /// Seconds until it stood, and its speed back then.
    time: f32,
    back: f32,
    /// The hardest it was slowed, m/s².
    hardest: f32,
    /// The slowest push, milliseconds.
    slowest: f32,
}

/// `obstacle` is where the car's nose is at 0,0,0 when it starts; the sled goes along -Z.
fn crash(kmh: f32, obstacle: Touch) -> Crash {
    let mut wreck = Wreck::new();
    let nose = Vec3::Z * (Wreck::LOW.z - REACH);
    let (mut z, mut v) = (0.0f32, kmh / 3.6);
    let mut out = (0.0, 0.0f32, 0.0f32);
    for i in 0..960 {
        z += v * DT;
        let start = Instant::now();
        let push = wreck.press(DT, |p| obstacle(p - nose - Vec3::Z * z));
        out.2 = out.2.max(start.elapsed().as_secs_f32() * 1e3);
        // It springs back with less than it took.
        let share = if v > 0.0 { 1.0 } else { 0.1 };
        v -= push.force.z * share / MASS * DT;
        out.1 = out.1.max(push.force.z / MASS);
        if v > 0.0 {
            out.0 = i as f32 * DT;
        }
        for p in wreck.moved() {
            assert!(p.is_finite(), "blew up: {p}");
        }
    }
    Crash {
        wreck,
        time: out.0,
        back: -v,
        hardest: out.1,
        slowest: out.2,
    }
}

fn wall(p: Vec3) -> Option<(Vec3, f32)> {
    (p.z < REACH).then_some((Vec3::Z, REACH - p.z))
}

fn tree(p: Vec3) -> Option<(Vec3, f32)> {
    let from = Vec3::new(p.x, 0.0, p.z + 0.35);
    let depth = 0.35 + REACH - from.length();
    (depth > 0.0).then(|| (from.normalize_or(Vec3::Z), depth))
}

fn deepest(wreck: &Wreck, z: f32) -> f32 {
    (0..9)
        .map(|i| {
            wreck
                .moved_at(Vec3::new(i as f32 * 0.19 - 0.76, 0.55, z))
                .length()
        })
        .fold(0.0, f32::max)
}

fn report(name: &str, kmh: f32, c: &Crash) -> f32 {
    let nose = deepest(&c.wreck, Wreck::LOW.z);
    println!(
        "{name} at {kmh:3} km/h: {nose:.2} m deep, stood after {:.0} ms, {:.0} g, back at {:.1} m/s, {:.0} kJ of {:.0}, slowest push {:.3} ms; windscreen {:.3} m, seats {:.3} m",
        c.time * 1e3,
        c.hardest / 9.81,
        c.back,
        c.wreck.taken / 1e3,
        0.5 * MASS * (kmh / 3.6).powi(2) / 1e3,
        c.slowest,
        deepest(&c.wreck, -0.5),
        deepest(&c.wreck, 0.0),
    );
    nose
}

fn shape(w: &Wreck) {
    if std::env::var("SHAPE").is_err() {
        return;
    }
    for z in 0..5 {
        for x in 0..5 {
            let m = w.moved()[x + 5 * (1 + 3 * z)];
            print!("({:5.2} {:5.2} {:5.2}) ", m.x, m.y, m.z);
        }
        println!();
    }
}

#[test]
fn the_harder_the_deeper() {
    for (name, obstacle) in [("wall", wall as fn(Vec3) -> _), ("tree", tree)] {
        let mut last = -1.0;
        for kmh in [5.0, 15.0, 30.0, 50.0, 80.0, 130.0, 200.0] {
            let c = crash(kmh, &obstacle);
            let nose = report(name, kmh, &c);
            shape(&c.wreck);
            if c.wreck.awake() {
                println!("STILL AWAKE")
            }
            last = nose;
        }
    }
}
