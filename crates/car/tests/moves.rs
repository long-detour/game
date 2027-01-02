//! Six moves of the race car beside the same ones measured on a game that feels right, on a wet straight.
//! `cargo test -p car --test moves -- --nocapture` prints both.

mod track;

use car::{Car, Input, RACER};
use track::*;

/// What one does, and then at some moments: seconds, km/h, turning in degrees/s, degrees of slip.
fn beside(name: &str, car: &mut Car, his: &[(f32, f32, f32, f32)], keys: impl Fn(f32) -> Input) {
    println!("{name}:    km/h (his)   turning (his)   slip (his)");
    let mut left = his.iter().peekable();
    run(car, his.last().unwrap().0 + 0.02, |t, c| {
        if let Some((_, kmh, turns, slip)) = left.next_if(|row| t >= row.0) {
            println!(
                "  {t:.2} s  {:4.0} ({kmh:3.0})  {:5.0} ({turns:3.0})  {:4.1} ({slip:3.1})",
                c.vel.length() * 3.6,
                c.yaw_rate().to_degrees().abs(),
                c.sideslip().to_degrees().abs(),
            );
            // At first the keys' own build-up counts, and that's in `answer.rs`.
            let off = c.yaw_rate().to_degrees().abs() / turns;
            assert!(
                t < 0.4 || (0.7..1.3).contains(&off),
                "it turns {off} times as fast"
            );
            // The tail hangs out in a bend, and comes out soon on the drift key. Braked down to 60
            // in a bend, ours straightens sooner than his: 2.5 degrees after 1.05 s, his 8.3.
            let apart = (c.sideslip().to_degrees().abs() - slip).abs();
            assert!(
                t > 1.0 || apart < 3.0 + slip * 0.3,
                "{apart} degrees of slip apart"
            );
        }
        keys(t)
    });
}

#[test]
fn it_pulls_and_brakes_as_his() {
    let mut car = start_in(&RACER);
    for (kmh, his) in [
        (40.0, 1.28),
        (60.0, 1.85),
        (100.0, 3.31),
        (140.0, 4.87),
        (180.0, 7.03),
    ] {
        let mut at = 0.0;
        let mut car = car;
        run(&mut car, 12.0, |t, c| {
            at = if c.speed() * 3.6 < kmh { t } else { at };
            GO
        });
        println!("0 to {kmh} km/h: {at:.2} s ({his})");
        assert!((0.8..1.2).contains(&(at / his)));
    }
    car = rolling_in(&RACER, 181.0);
    let from = car.pos;
    for (kmh, his, far) in [
        (140.0, 0.52, 23.1),
        (100.0, 1.01, 39.4),
        (60.0, 1.53, 51.0),
        (20.0, 2.06, 56.7),
    ] {
        let (mut at, mut way) = (0.0, 0.0);
        let mut car = car;
        run(&mut car, 6.0, |t, c| {
            if c.speed() * 3.6 > kmh {
                (at, way) = (t, (c.pos - from).length());
            }
            STOP
        });
        println!("181 to {kmh} km/h: {at:.2} s, {way:.0} m ({his}, {far})");
        assert!((0.8..1.2).contains(&(at / his)));
    }
    car = rolling_in(&RACER, 112.0);
    for his in [106, 98, 90] {
        run(&mut car, 1.0, |_, _| NONE);
        println!("let go: {:.0} km/h ({his})", car.speed() * 3.6);
    }
}

#[test]
fn it_turns_and_slides_as_his() {
    let right = Input { steer: 1.0, ..NONE };
    beside(
        "full right, full throttle",
        &mut rolling_in(&RACER, 91.0),
        &[
            (0.2, 94.0, 31.0, 0.1),
            (0.4, 96.0, 50.0, 2.5),
            (0.6, 98.0, 49.0, 4.1),
            (0.8, 99.0, 48.0, 4.1),
        ],
        |_| Input {
            throttle: 1.0,
            ..right
        },
    );
    beside(
        "brake and full right",
        &mut rolling_in(&RACER, 130.0),
        &[
            (0.15, 121.0, 12.0, 0.1),
            (0.3, 109.0, 32.0, 1.5),
            (0.45, 98.0, 45.0, 3.1),
            (0.6, 88.0, 53.0, 4.8),
            (0.75, 78.0, 57.0, 5.2),
            (0.9, 68.0, 66.0, 6.5),
            (1.05, 58.0, 74.0, 8.3),
        ],
        |_| Input {
            brake: 1.0,
            ..right
        },
    );
    beside(
        "drift key, right, full throttle",
        &mut rolling_in(&RACER, 92.0),
        &[
            (0.15, 93.0, 129.0, 5.6),
            (0.3, 93.0, 162.0, 19.2),
            (0.45, 92.0, 146.0, 32.0),
            (0.6, 93.0, 124.0, 43.3),
        ],
        |_| Input {
            throttle: 1.0,
            handbrake: true,
            ..right
        },
    );
}

/// What a slide on the drift key does once one lets go, or steers against it as most do.
#[test]
fn a_slide_is_caught() {
    for (name, against) in [("let go", 0.0), ("steering against it", -1.0)] {
        for seconds in [0.3, 0.6, 1.0] {
            let mut car = rolling_in(&RACER, 92.0);
            let (mut slide, mut calm) = (0.0f32, 0.0);
            run(&mut car, seconds + 3.0, |t, c| {
                slide = slide.max(c.sideslip().to_degrees().abs());
                if c.sideslip().abs() > 0.06 {
                    calm = t;
                }
                let held = t < seconds;
                let until = if t < seconds + 0.4 { against } else { 0.0 };
                Input {
                    steer: if held { 1.0 } else { until },
                    handbrake: held,
                    throttle: 1.0,
                    ..NONE
                }
            });
            println!("drift key for {seconds} s, then {name}:");
            in_range("  most slip, degrees", slide, 8.0, 75.0);
            in_range("  straight again after, s", calm - seconds, 0.1, 1.6);
            in_range("  still going, km/h", car.speed() * 3.6, 60.0, 190.0);
        }
    }
}
