//! What the car feels like, in numbers, driven with on/off keys as a keyboard gives them.
//! `cargo test -p car -- --nocapture` prints them.

mod track;

use car::{Car, Input, STEP};
use glam::Vec3;
use track::{GO, NONE, Plain, STOP, hold, in_range, rolling, run, start};

fn pitch(car: &Car) -> f32 {
    car.forward().y.asin().to_degrees()
}

/// Positive when it leans to its left, as it should in a right-hand bend.
fn roll(car: &Car) -> f32 {
    (car.rot * Vec3::X).y.asin().to_degrees()
}

#[test]
fn accelerates() {
    let mut car = start();
    let (mut to_50, mut to_100, mut squat) = (0.0, 0.0, 0.0f32);
    let mut gears = vec![];
    run(&mut car, 60.0, |t, c| {
        let kmh = c.speed() * 3.6;
        if kmh < 50.0 {
            to_50 = t
        }
        if kmh < 100.0 {
            to_100 = t
        }
        if t < 3.0 {
            squat = squat.max(pitch(c))
        }
        if gears.last() != Some(&c.gear) {
            gears.push(c.gear);
            println!(
                "   gear {} at {t:.1} s, {kmh:.0} km/h, {:.0} rpm",
                c.gear, c.rpm
            )
        }
        GO
    });
    in_range("0-50 km/h, s", to_50, 2.0, 3.6);
    in_range("0-100 km/h, s", to_100, 5.5, 8.5);
    in_range("nose up when pulling away, degrees", squat, 0.7, 3.0);
    in_range("top speed, km/h", car.speed() * 3.6, 175.0, 225.0);
    in_range("drifts off a straight line, m", car.pos.x.abs(), 0.0, 0.5);
}

#[test]
fn brakes() {
    let mut car = rolling(100.0);
    let from = car.pos;
    let (mut dive, mut stopped, mut bite, mut most) = (0.0f32, 0.0, 0.0, 0.0f32);
    run(&mut car, 5.0, |t, c| {
        if t < 0.05 {
            return STOP;
        }
        dive = dive.min(pitch(c));
        most = most.max(c.felt.z);
        if c.felt.z < 7.0 && bite == 0.0 || t < 0.06 {
            stopped = t
        }
        if c.felt.z >= 7.0 && bite == 0.0 {
            bite = t
        }
        if c.speed() > 0.3 {
            stopped = t;
            STOP
        } else {
            NONE
        }
    });
    in_range("100-0 km/h, m", (car.pos - from).length(), 34.0, 48.0);
    in_range("100-0 km/h, s", stopped, 2.4, 3.6);
    in_range("brakes bite after, s", bite, 0.05, 0.30);
    in_range("nose down when braking, degrees", -dive, 1.2, 3.5);
    in_range("most braking, m/s2", most, 8.5, 12.5);
    in_range(
        "still moving after the stop, m/s",
        car.vel.length(),
        0.0,
        0.05,
    );
}

/// One key held from straight ahead.
fn step_steer(kmh: f32) {
    let mut car = rolling(kmh);
    let mut yaw = vec![];
    let (mut lean, mut slide) = (0.0f32, 0.0f32);
    run(&mut car, 2.5, |_, c| {
        yaw.push(c.yaw_rate());
        lean = lean.max(roll(c));
        slide = slide.max(c.sideslip().abs().to_degrees());
        Input {
            steer: 1.0,
            ..hold(c, kmh)
        }
    });
    if std::env::var("TRACE").is_ok() {
        for y in yaw.iter().step_by(12) {
            print!("{:.2} ", y)
        }
        println!();
    }
    let end = yaw[yaw.len() - 60..].iter().sum::<f32>() / 60.0;
    let rise = yaw.iter().position(|y| *y > end * 0.9).unwrap() as f32 * STEP;
    let start = yaw.iter().position(|y| *y > end * 0.1).unwrap() as f32 * STEP;
    let most = yaw.iter().fold(0.0f32, |a, b| a.max(*b));
    println!("full right key at {kmh} km/h");
    in_range("  the car answers after, s", start, 0.01, 0.15);
    let half = yaw.iter().position(|y| *y > end * 0.5).unwrap() as f32 * STEP;
    in_range("  half of it after, s", half, 0.05, 0.42);
    // A held key builds up to full lock, so that a tap can be small.
    in_range("  90% of the turning after, s", rise, 0.10, 0.80);
    in_range("  overshoot, %", (most / end - 1.0) * 100.0, 0.0, 22.0);
    in_range("  grip used, g", end * car.speed() / 9.81, 0.85, 1.15);
    in_range("  body roll, degrees", lean, 2.5, 6.0);
    in_range("  most sideslip, degrees", slide, 0.5, 9.0);
}

#[test]
fn turns_at_60() {
    step_steer(60.0)
}
#[test]
fn turns_at_100() {
    step_steer(100.0)
}
#[test]
fn turns_at_140() {
    step_steer(140.0)
}

/// A short tap should nudge the car, then leave it going straight.
#[test]
fn taps() {
    for (kmh, low, high) in [(60.0, 0.8, 4.0), (100.0, 0.4, 3.0), (140.0, 0.3, 2.5)] {
        let mut car = rolling(kmh);
        run(&mut car, 0.1, |_, c| Input {
            steer: 1.0,
            ..hold(c, kmh)
        });
        run(&mut car, 0.6, |_, c| hold(c, kmh));
        let settled = car.yaw_rate().to_degrees().abs();
        println!("a 0.1 s tap at {kmh} km/h");
        let f = car.forward();
        in_range(
            "  turns it, degrees",
            f.x.atan2(-f.z).to_degrees(),
            low,
            high,
        );
        in_range("  still turning 0.6 s later, degrees/s", settled, 0.0, 1.0);
    }
}

#[test]
fn stands_on_a_hill_and_reverses() {
    let hill = Plain { slope: 0.12 };
    let mut car = Car::new(
        Vec3::ZERO,
        Vec3::NEG_Z,
        Vec3::new(0.0, 1.0, 0.12).normalize(),
    );
    let from = car.pos;
    for _ in 0..240 {
        car.step(
            &Input {
                handbrake: true,
                ..NONE
            },
            &hill,
        )
    }
    in_range(
        "creep on a 12% hill in 2 s, m",
        (car.pos - from).length(),
        0.0,
        0.1,
    );

    let mut car = start();
    run(&mut car, 3.0, |_, _| STOP);
    in_range("reversing after 3 s, km/h", -car.speed() * 3.6, 12.0, 60.0);
    run(&mut car, 5.0, |_, _| GO);
    in_range(
        "and forward again after 5 s, km/h",
        car.speed() * 3.6,
        20.0,
        100.0,
    );
}
