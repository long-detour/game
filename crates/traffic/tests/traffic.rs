//! The others, watched for minutes in a second. `cargo test -p traffic -- --nocapture`.

use car::{Car, Input, STEP};
use robot::{
    Style, Track,
    crash::{Crash, Kind},
    keys,
};
use traffic::{COUNT, Traffic};
use wreck::Wreck;

fn you(track: &Track, s: f32) -> Car {
    let f = track.0.at(s);
    Car::new(f.pos + f.right * 1.8, f.fwd, f.up)
}

struct Seen {
    knocks: usize,
    hardest: f32,
    met: usize,
    passed: usize,
    driven_round: usize,
    fell: usize,
    off_road: f32,
}

fn watch(seconds: f32, s: f32, mut hands: impl FnMut(f32, &Car, &Track) -> Input) -> (Seen, Car) {
    let track = Track::default();
    let mut car = you(&track, s);
    let mut wreck = Wreck::new();
    let mut traffic = Traffic::new(&track.0, s, 150.0, 11);
    let mut seen = Seen {
        knocks: 0,
        hardest: 0.0,
        met: 0,
        passed: 0,
        driven_round: 0,
        fell: 0,
        off_road: 0.0,
    };
    let mut sides = [0.0f32; COUNT];
    let mut lives = [0; COUNT];
    for i in 0..(seconds / STEP) as usize {
        let input = hands(i as f32 * STEP, &car, &track);
        car.step(&input, &track);
        traffic.step((&mut car, &mut wreck), &track.0, &track);
        let here = track.0.nearest(car.pos.x, car.pos.z).0;
        for (k, other) in traffic.others.iter().enumerate() {
            assert!(other.car.pos.is_finite());
            let side = (other.s - here).signum();
            if lives[k] == other.life && sides[k] > 0.0 && side < 0.0 {
                if other.way > 0.0 {
                    seen.passed += 1
                } else {
                    seen.met += 1
                }
            }
            if lives[k] == other.life && sides[k] < 0.0 && side > 0.0 && other.way > 0.0 {
                seen.driven_round += 1
            }
            (sides[k], lives[k]) = (side, other.life);
            if other.real {
                let (_, lateral) = track.0.nearest(other.car.pos.x, other.car.pos.z);
                if lateral.abs() > 3.6 {
                    seen.off_road += STEP
                }
                if (other.car.rot * glam::Vec3::Y).y < 0.5 {
                    seen.fell += 1
                }
            }
        }
        if let Some(knock) = car.knock.take() {
            seen.knocks += 1;
            seen.hardest = seen.hardest.max(knock.speed);
        }
    }
    (seen, car)
}

/// Somebody who stays in lane and brakes for whoever is in front never gets hit.
#[test]
fn leaves_a_careful_driver_alone() {
    let style = Style {
        lane: 1.8,
        top: 15.0,
        bends: 3.0,
        ..Style::default()
    };
    let (seen, _) = watch(240.0, 6.0, |_, car, track| keys(car, &track.0, &style));
    println!(
        "careful, 4 min: met {}, passed {}, {} knocks, hardest {:.1} m/s, others off the road {:.1} s",
        seen.met, seen.passed, seen.knocks, seen.hardest, seen.off_road
    );
    assert_eq!(seen.knocks, 0);
    assert!(seen.met >= 4, "an empty road");
    assert!(seen.off_road < 0.5 && seen.fell == 0);
}

#[test]
fn wait_for_somebody_who_stops() {
    let (seen, _) = watch(120.0, 400.0, |_, _, _| Input::default());
    println!(
        "parked in the lane, 2 min: met {}, {} came round, {} knocks, hardest {:.1} m/s",
        seen.met, seen.driven_round, seen.knocks, seen.hardest
    );
    assert!(seen.hardest < 1.0, "ran into a parked car");
    assert!(seen.driven_round >= 1, "nobody dared to go round");
}

/// On the wrong side of the road they dodge as well as they can.
#[test]
fn dodge_a_madman() {
    let style = Style {
        lane: -1.8,
        top: 24.0,
        bends: 5.0,
        ..Style::default()
    };
    let (seen, car) = watch(180.0, 6.0, |_, car, track| keys(car, &track.0, &style));
    println!(
        "wrong side, 3 min: met {}, {} knocks, hardest {:.1} m/s, others off the road {:.1} s",
        seen.met, seen.knocks, seen.hardest, seen.off_road
    );
    assert!(car.pos.is_finite() && seen.fell == 0);
}

/// Running into the back of a slower car pushes it on and costs you speed: together no more
/// than there was.
#[test]
fn a_shunt_shares_the_speed() {
    let track = Track::default();
    let f = track.0.at(100.0);
    let mut a = Car::new(f.pos + f.right * 1.8, f.fwd, f.up);
    let mut b = Car::new(f.pos + f.right * 1.8 + f.fwd * 6.0, f.fwd, f.up);
    a.vel = f.fwd * 20.0;
    b.vel = f.fwd * 8.0;
    for w in a.wheels.iter_mut() {
        w.spin = 20.0 / car::WHEEL_RADIUS
    }
    for w in b.wheels.iter_mut() {
        w.spin = 8.0 / car::WHEEL_RADIUS
    }
    let mut high = 0.0f32;
    for _ in 0..90 {
        a.step(&Input::default(), &track);
        b.step(&Input::default(), &track);
        car::bump(&mut a, &mut b);
        high = high.max((a.pos.y - f.pos.y).max(b.pos.y - f.pos.y));
    }
    println!(
        "a 43 km/h shunt: {:.0} and {:.0} km/h after, highest {high:.2} m, knocks {:.1} and {:.1}",
        a.speed() * 3.6,
        b.speed() * 3.6,
        a.knock.unwrap().speed,
        b.knock.unwrap().speed
    );
    assert!(b.speed() > a.speed() - 1.0 && b.speed() < 20.0 && a.speed() > 5.0 && high < 1.0);
}

/// They know that a wet road is slippery.
#[test]
fn keep_to_the_road_in_a_storm() {
    let style = Style {
        lane: 1.8,
        top: 15.0,
        bends: 2.5,
        ..Style::default()
    };
    let start = 2.0 * road::MILE + 50.0;
    let (seen, car) = watch(110.0, start, |_, car, track| keys(car, &track.0, &style));
    let track = Track::default();
    let wettest = (0..160).map(|i| track.0.storm(start + 10.0 * i as f32));
    println!(
        "through the storm ({:.1} at its worst), to {:.0} m: met {}, {} knocks, hardest {:.1} m/s, others off the road {:.1} s",
        wettest.fold(0.0, f32::max),
        track.0.nearest(car.pos.x, car.pos.z).0,
        seen.met,
        seen.knocks,
        seen.hardest,
        seen.off_road
    );
    assert_eq!(seen.knocks, 0);
    assert!(seen.off_road < 0.5 && seen.fell == 0);
}

/// Hoot at somebody slow in front, and they let you by.
#[test]
fn a_hoot_makes_room() {
    let track = Track::default();
    let mut car = you(&track, 300.0);
    let mut wreck = Wreck::new();
    let mut traffic = Traffic::new(&track.0, 300.0, 25.0, 11);
    let (mut widest, mut before) = (0.0f32, 0.0);
    for i in 0..(9.0 / STEP) as usize {
        if i == 240 {
            before = track
                .0
                .nearest(traffic.others[0].car.pos.x, traffic.others[0].car.pos.z)
                .1;
            traffic.hoot(&car);
        }
        let style = Style {
            lane: 1.8,
            top: 14.0,
            bends: 3.0,
            ..Style::default()
        };
        car.step(&keys(&car, &track.0, &style), &track);
        traffic.step((&mut car, &mut wreck), &track.0, &track);
        let other = &traffic.others[0].car;
        widest = widest.max(track.0.nearest(other.pos.x, other.pos.z).1);
    }
    println!("in lane at {before:.1} m from the middle, after a hoot {widest:.1} m");
    assert!(widest > before + 0.5 && widest < 3.2);
    assert!(car.knock.is_none());
}

/// `?crash=car`: whoever stands in the way stays there until they're hit, and doesn't drive off
/// backwards with their foot on the brake.
#[test]
fn somebody_shaken_stands_still() {
    let track = Track::default();
    let mut crash = Crash::find(Kind::Car, &track.0, 300.0).expect("nowhere to crash");
    let mut you = crash.car(&track.0, &car::COUPE);
    let mut traffic = Traffic::new(&track.0, crash.from, 300.0, 11);
    traffic.stands(&track.0, crash.to);
    let mut wreck = Wreck::new();
    let mut hardest = 0.0f32;
    for _ in 0..(6.0 / STEP) as usize {
        let input = crash.drive(&you);
        you.step_bending(&input, &track, &mut wreck);
        traffic.step((&mut you, &mut wreck), &track.0, &track);
        let other = &traffic.others[0];
        if hardest < 1.0 {
            assert!(
                (other.s - crash.to).abs() < 0.5,
                "drove off to {:.1}",
                other.s
            );
        }
        hardest = hardest.max(you.thump);
    }
    println!("hit it at {hardest:.1} m/s");
    assert!(hardest > 5.0, "missed it");
    assert!(traffic.others[0].car.vel.length() < 1.0 && you.vel.length() < 2.0);
}

/// You sit in your wreck in your lane: somebody stops, stays a little, and drives on. One
/// does, and no more.
#[test]
fn somebody_stops_after_a_crash() {
    let track = Track::default();
    for (kind, at) in [
        (Kind::Tree, 300.0),
        (Kind::Tree, 2500.0),
        (Kind::Car, 3700.0),
    ] {
        let mut crash = Crash::find(kind, &track.0, at).expect("a place for it");
        let (mut car, mut wreck) = (crash.car(&track.0, &car::COUPE), Wreck::new());
        let mut traffic = Traffic::new(&track.0, crash.from, 150.0, 11);
        if kind == Kind::Car {
            traffic.stands(&track.0, crash.to);
        }
        let (mut stops, mut stood, mut needs) = (None, 0.0, None);
        for i in 0..(180.0 / STEP) as usize {
            let input = crash.drive(&car);
            car.step_bending(&input, &track, &mut wreck);
            traffic.step((&mut car, &mut wreck), &track.0, &track);
            let now = i as f32 * STEP;
            if traffic.you_need_help() {
                needs = needs.or(Some(now));
            }
            let kind = traffic
                .others
                .iter()
                .find(|o| o.hazard() && o.shaken == 0.0);
            if let Some(kind) = kind.filter(|o| o.car.speed().abs() < 0.4) {
                stops = stops.or(Some((now, kind.car.pos.distance(car.pos), kind.car.pos)));
                stood += STEP;
            }
        }
        println!("{kind:?} at {at}: hurt {needs:?}, stopped {stops:?}, stood {stood:.1} s");
        let (_, far, _) = stops.expect("nobody stops");
        assert!((6.0..35.0).contains(&far), "{far:.0} m away");
        assert!((17.0..21.0).contains(&stood), "stood for {stood:.0} s");
        assert!(traffic.others.iter().all(|o| !o.hazard() || o.shaken > 0.0));
    }
}

/// Whoever is hit hard doesn't just drive off: they stay a while, as you'd hope, and then they do.
#[test]
fn nobody_hits_and_runs() {
    let track = Track::default();
    for (speed, stays) in [(4.0, 0.0..8.0), (16.0, 14.0..25.0)] {
        let mut car = you(&track, 300.0);
        let mut wreck = Wreck::new();
        let mut traffic = Traffic::new(&track.0, 300.0, 14.0, 11);
        car.vel = car.forward() * (traffic.others[0].car.speed() + speed);
        for wheel in &mut car.wheels {
            wheel.spin = car.vel.length() / car::WHEEL_RADIUS;
        }
        let (mut hit, mut left) = (None, None);
        for i in 0..(60.0 / STEP) as usize {
            let input = Input {
                throttle: if hit.is_none() { 1.0 } else { 0.0 },
                handbrake: hit.is_some(),
                ..Input::default()
            };
            car.step_bending(&input, &track, &mut wreck);
            traffic.step((&mut car, &mut wreck), &track.0, &track);
            let now = i as f32 * STEP;
            if car.thump > 1.0 {
                hit = hit.or(Some(now));
            }
            let other = &traffic.others[0];
            if hit.is_some_and(|hit| now > hit + 0.5) && other.shaken == 0.0 {
                left = left.or(Some(now));
            }
        }
        let stayed = left.expect("stays for ever") - hit.expect("missed it");
        let bent = traffic.wrecks[0].taken / 1000.0;
        println!("{speed} m/s faster: {bent:.0} kJ in theirs, stayed {stayed:.1} s");
        assert!(stays.contains(&stayed));
    }
}

/// You got out and stand in the lane: they stop for you, hoot, and none of them touches you.
#[test]
fn nobody_runs_you_over() {
    let track = Track::default();
    let mut car = you(&track, 1900.0);
    // Parked on the grass, well out of the way.
    let f = track.0.at(1900.0);
    car.pos += f.right * 8.0;
    let mut wreck = Wreck::new();
    let mut traffic = Traffic::new(&track.0, 1900.0, -150.0, 11);
    let here = track.0.beside(1910.0, 1.8);
    traffic.afoot = Some(here);
    let (mut nearest, mut hooted, mut held) = (f32::MAX, false, 0.0f32);
    for _ in 0..(90.0 / STEP) as usize {
        let still = Input {
            handbrake: true,
            ..Input::default()
        };
        car.step(&still, &track);
        traffic.step((&mut car, &mut wreck), &track.0, &track);
        for other in &traffic.others {
            let to = other.car.rot.inverse() * (here - other.car.pos);
            let beside = (to.x.abs() - 0.95).max(to.z.abs() - 2.2);
            nearest = nearest.min(beside);
            if other.way > 0.0 && (0.0..30.0).contains(&(1910.0 - other.s)) {
                hooted |= other.horn;
                held = held.max(f32::from(u8::from(other.car.vel.length() < 1.0)));
            }
        }
    }
    println!("nearest {nearest} m, hooted {hooted}, stopped {held}");
    assert!(nearest > 0.35);
    assert!(hooted && held > 0.0);
}
