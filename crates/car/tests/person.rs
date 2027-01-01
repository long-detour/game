//! Somebody with a keyboard and human reactions drives the real road: can they keep in lane,
//! and how busy are their fingers?

use car::{COUPE, Car, Input, Make, PICKUP, STEP};
use road::Road;
use robot::Track;
use std::collections::VecDeque;

const LANE: f32 = 1.8;

#[derive(Default)]
struct Trip {
    time: f32,
    worst: f32,
    off: f32,
    taps: usize,
    slide: f32,
    thump: f32,
    fastest: f32,
    airborne: f32,
    lurch: f32,
    fidget: f32,
}

impl Trip {
    /// Writes down a step, where the road has this `bend`.
    fn note(&mut self, car: &Car, lateral: f32, bend: f32) {
        let v = car.speed();
        let off = (lateral - LANE).abs();
        self.worst = self.worst.max(off);
        if lateral.abs() > 3.7 - 0.75 {
            self.off += STEP
        }
        self.slide = self.slide.max(car.sideslip().abs().to_degrees());
        self.thump = self.thump.max(car.thump);
        self.fastest = self.fastest.max(v * 3.6);
        self.lurch = self.lurch.max(car.felt.x.abs());
        // Sideways pull the bend didn't ask for.
        let needed = v * v * bend;
        self.fidget += (car.felt.x - needed).powi(2) * STEP;
        if car.wheels.iter().all(|w| w.load == 0.0) {
            self.airborne += STEP
        }
    }
}

/// `pace`: the sideways pull, in g, this person is happy with in bends.
fn trip(make: &'static Make, pace: f32, limit: f32, reaction: f32) -> Trip {
    trip_in(make, 0, pace, limit, reaction)
}

/// What somebody at `s` does who's happy with this (pace, limit, reaction).
fn looks(road: &Road, car: &Car, s: f32, (pace, limit, reaction): (f32, f32, f32)) -> Input {
    let v = car.speed();
    // Where the car will be in a moment, against where the lane is.
    let ahead = 0.45 + reaction;
    let turn = car.yaw_rate() * ahead * 0.5;
    let dir = glam::Quat::from_rotation_y(-turn) * car.vel;
    let will = car.pos + dir * ahead;
    let miss = road.nearest(will.x, will.z).1 - LANE;
    let slack = 0.45;
    let steer = if miss > slack {
        -1.0
    } else if miss < -slack {
        1.0
    } else {
        0.0
    };
    // The bends coming up set the speed.
    let mut safe = limit;
    for k in 0..30 {
        let d = k as f32 * 5.0;
        let bend = road.at(s + d).curvature.abs().max(1e-4);
        safe = safe.min(((pace * 9.81 / bend) + 2.0 * 5.0 * d).sqrt());
    }
    Input {
        steer,
        throttle: if v < safe - 0.5 { 1.0 } else { 0.0 },
        brake: if v > safe + 1.5 { 1.0 } else { 0.0 },
        ..Input::default()
    }
}

fn print_step(car: &Car, time: f32, (s, lateral): (f32, f32), key: f32) {
    println!(
        "{:6.1} s={s:6.0} {:5.0} km/h lat {lateral:5.2} key {:2.0} steer {:5.2} slip {:5.1} gear {} rpm {:4.0} g {:5.2}",
        time,
        car.speed() * 3.6,
        key,
        car.steer,
        car.sideslip().to_degrees(),
        car.gear,
        car.rpm,
        car.felt.x / 9.81
    );
}

/// The same in another mile, counted from 0.
fn trip_in(make: &'static Make, mile: i32, pace: f32, limit: f32, reaction: f32) -> Trip {
    let start = mile as f32 * road::MILE;
    let road = Track(Road::default());
    let f = road.0.at(start + 5.0);
    let mut car = Car::of(make, f.pos + f.right * LANE, f.fwd, f.up);
    let mut seen: VecDeque<Input> =
        VecDeque::from(vec![Input::default(); (reaction / STEP) as usize]);
    let mut trip = Trip::default();
    let mut last = 0.0;
    let trace = std::env::var("TRACE").is_ok();
    for i in 0..(240.0 / STEP) as usize {
        let (s, lateral) = road.0.nearest(car.pos.x, car.pos.z);
        if s > start + 1609.0 {
            break;
        }
        seen.push_back(looks(&road.0, &car, s, (pace, limit, reaction)));
        let mut keys = seen.pop_front().unwrap();
        keys.bend = if lateral.abs() < 3.7 {
            road.0.at(s + car.speed() * 0.1).curvature
        } else {
            0.0
        };
        if keys.steer != last && keys.steer != 0.0 {
            trip.taps += 1
        }
        last = keys.steer;
        car.step(&keys, &road);
        trip.time = i as f32 * STEP;
        trip.note(&car, lateral, road.0.at(s).curvature);
        if std::env::var("WHERE").is_ok() && (lateral - LANE).abs() > 4.5 && trip.time > 3.0 {
            println!(
                "LEFT reaction {reaction:.2} at s={s:.0}, {:.0} km/h, bend radius {:.0}, slip {:.0}",
                car.speed() * 3.6,
                1.0 / road.0.at(s).curvature,
                car.sideslip().to_degrees()
            );
            return trip;
        }
        if trace && i % 60 == 0 {
            print_step(&car, trip.time, (s, lateral), keys.steer);
        }
    }
    trip.fidget = (trip.fidget / trip.time).sqrt() / 9.81;
    trip
}

fn drives(name: &str, pace: f32, limit: f32, worst: f32) {
    let t = trip(&COUPE, pace, limit / 3.6, 0.2);
    println!(
        "{name}: mile 1 in {:.0} s, fastest {:.0} km/h",
        t.time, t.fastest
    );
    println!(
        "  furthest from the lane's middle {:.2} m, wheels off the asphalt {:.1} s",
        t.worst, t.off
    );
    println!(
        "  {:.2} steering taps a second, most sideslip {:.1} degrees, most pull {:.2} g, in the air {:.2} s, needless pull {:.3} g, hardest hit {:.1} m/s",
        t.taps as f32 / t.time,
        t.slide,
        t.lurch / 9.81,
        t.airborne,
        t.fidget,
        t.thump
    );
    assert!(t.time < 200.0, "never arrived");
    assert!(t.worst < worst, "{} m from the lane's middle", t.worst);
    assert!(t.thump < 0.5, "hit something");
}

#[test]
fn easy() {
    drives("easy", 0.35, 80.0, 1.3)
}
#[test]
fn brisk() {
    drives("brisk", 0.55, 110.0, 1.8)
}
#[test]
fn hard() {
    drives("hard", 0.62, 125.0, 2.6)
}

/// Different people: from quick to sleepy, at each pace.
#[test]
fn many_people() {
    people(&COUPE);
}

#[test]
fn many_people_in_a_pickup() {
    people(&PICKUP);
}

fn people(make: &'static Make) {
    // Beyond 125 km/h whether somebody slow makes it is a coin toss, and differs from one
    // processor to the next, so those paces are only printed.
    for (name, pace, limit, may_crash) in [
        ("easy", 0.35, 80.0, 0),
        ("brisk", 0.55, 110.0, 0),
        ("fast", 0.62, 125.0, 1),
        ("faster", 0.66, 140.0, 9),
        ("hard", 0.70, 160.0, 9),
    ] {
        let trips: Vec<Trip> = (0..9)
            .map(|i| trip(make, pace, limit / 3.6, 0.14 + 0.02 * i as f32))
            .collect();
        let crashed = trips
            .iter()
            .filter(|t| t.thump > 0.5 || t.time > 200.0)
            .count();
        let mean = |f: fn(&Trip) -> f32| trips.iter().map(f).sum::<f32>() / trips.len() as f32;
        println!(
            "PEOPLE in {} kg, {name}: {crashed} of 9 crashed, {:.1} s off the asphalt, {:.2} m from the lane at worst, {:.3} g needless, slide {:.1} degrees",
            make.mass,
            mean(|t| t.off),
            mean(|t| t.worst),
            mean(|t| t.fidget),
            mean(|t| t.slide)
        );
        assert!(crashed <= may_crash, "{crashed} crashed");
    }
}

/// The same road with a stick and triggers, held as a thumb would.
#[test]
fn gamepad() {
    let road = Track(Road::default());
    let f = road.0.at(5.0);
    let mut car = Car::new(f.pos + f.right * LANE, f.fwd, f.up);
    let (mut worst, mut time, mut fidget, mut stick) = (0.0f32, 0.0, 0.0, 0.0f32);
    let mut wanted = VecDeque::from(vec![Input::default(); (0.2 / STEP) as usize]);
    while car.pos.distance(f.pos) < 9e9 && time < 200.0 {
        let (s, lateral) = road.0.nearest(car.pos.x, car.pos.z);
        if s > 1609.0 {
            break;
        }
        let v = car.speed();
        let mut safe = 30.0f32;
        for k in 0..30 {
            let bend = road.0.at(s + k as f32 * 5.0).curvature.abs().max(1e-4);
            safe = safe.min(((5.4 / bend) + 50.0 * k as f32).sqrt());
        }
        let ahead = road.0.at(s + 6.0 + v * 0.7);
        wanted.push_back(car::follow(&car, ahead.pos + ahead.right * LANE, safe));
        let mut input = wanted.pop_front().unwrap();
        // A thumb takes a moment to get there.
        stick += (input.steer - stick) * (STEP / 0.08);
        input.steer = stick;
        car.step(&input, &road);
        time += STEP;
        worst = worst.max((lateral - LANE).abs());
        fidget += (car.felt.x - v * v * road.0.at(s).curvature).powi(2) * STEP;
    }
    println!(
        "GAMEPAD: mile 1 in {time:.0} s, {worst:.2} m from the lane at worst, needless pull {:.3} g",
        (fidget / time).sqrt() / 9.81
    );
    assert!(time < 90.0 && worst < 1.9);
}

/// The storm in mile 3: whoever slows down for it gets through. Whoever doesn't mostly
/// does too, but sliding; much faster than that ends in the grass.
#[test]
fn storm() {
    in_the_storm(&COUPE);
}

#[test]
fn storm_in_a_pickup() {
    in_the_storm(&PICKUP);
}

fn in_the_storm(make: &'static Make) {
    for (name, pace, limit, may_crash) in [
        ("careful", 0.28, 75.0, 0),
        ("brisk", 0.42, 95.0, 0),
        ("as if it were dry", 0.55, 110.0, 4),
        ("far too fast", 0.62, 125.0, 9),
    ] {
        let trips: Vec<Trip> = (0..9)
            .map(|i| trip_in(make, 2, pace, limit / 3.6, 0.14 + 0.02 * i as f32))
            .collect();
        let crashed = trips
            .iter()
            .filter(|t| t.thump > 0.5 || t.time > 200.0)
            .count();
        let most = |f: fn(&Trip) -> f32| trips.iter().map(f).fold(0.0, f32::max);
        println!(
            "STORM in {} kg, {name}: {crashed} of 9 crashed, {:.1} m from the lane, {:.1} s off the asphalt, slide {:.1} degrees, {:.0} s",
            make.mass,
            most(|t| t.worst),
            most(|t| t.off),
            most(|t| t.slide),
            most(|t| t.time)
        );
        assert!(crashed <= may_crash, "{crashed} crashed");
    }
}
