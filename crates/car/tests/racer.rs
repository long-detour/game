//! The race car on a soaked track: much faster than the others, and it holds on.
//! `cargo test -p car --test racer -- --nocapture` prints the numbers.

mod track;

use car::{Input, RACER};
use robot::{Style, Track, drive};
use track::{GO, STOP, hold, in_range, rolling_in, run, start_in};

#[test]
fn it_is_fast() {
    let mut car = start_in(&RACER);
    let (mut hundred, mut two) = (0.0, 0.0);
    run(&mut car, 40.0, |t, c| {
        let kmh = c.speed() * 3.6;
        hundred = if kmh < 100.0 { t } else { hundred };
        two = if kmh < 200.0 { t } else { two };
        GO
    });
    in_range("0-100 km/h, s", hundred, 2.8, 4.6);
    in_range("0-200 km/h, s", two, 8.0, 13.5);
    in_range("top speed, km/h", car.speed() * 3.6, 255.0, 310.0);
}

#[test]
fn it_brakes_and_turns() {
    let mut car = rolling_in(&RACER, 200.0);
    let (from, mut far) = (car.pos, 0.0f32);
    run(&mut car, 6.0, |_, c| {
        far = far.max((c.pos - from).length());
        STOP
    });
    in_range("200-0 km/h, m", far, 60.0, 130.0);
    for (kmh, low, high) in [(80.0, 1.6, 2.4), (140.0, 1.7, 2.6), (200.0, 1.8, 2.9)] {
        let mut car = rolling_in(&RACER, kmh);
        let (mut slide, mut grip) = (0.0f32, 0.0);
        run(&mut car, 2.5, |_, c| {
            slide = slide.max(c.sideslip().abs().to_degrees());
            grip = c.yaw_rate() * c.speed() / 9.81;
            Input {
                steer: 1.0,
                ..hold(c, kmh)
            }
        });
        println!("full right key at {kmh} km/h");
        in_range("  grip used, g", grip, low, high);
        in_range("  most sideslip, degrees", slide, 0.3, 9.0);
    }
}

/// The robot takes it round the whole lap, and the others as well.
#[test]
fn it_gets_round_the_lap() {
    let track = Track(road::Road::track());
    let length = track.0.lap().unwrap().length();
    for (make, top, bends) in [
        (&RACER, 70.0, 10.0),
        (&car::COUPE, 45.0, 6.5),
        (&car::PICKUP, 45.0, 6.0),
    ] {
        let style = Style {
            way: road::Way::Long,
            make,
            lane: 0.0,
            top,
            bends,
        };
        let r = drive(&track, 5.0, length - 5.0, &style).unwrap();
        println!(
            "{} kg: {:.0} s, fastest {:.0} km/h, {:.1} m from the middle at worst, at {:.0} m",
            make.mass,
            r.seconds,
            r.fastest * 3.6,
            r.astray,
            r.astray_at
        );
        assert!(r.astray < 4.0 && r.flying < 0.1);
    }
}
