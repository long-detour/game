//! How the car slides, and how it comes back from that, in numbers.
//! `cargo test -p car -- --nocapture` prints them.

mod track;

use car::Input;
use track::{GO, NONE, STOP, hold, in_range, rolling, run};

/// Full steering and full throttle: the tail steps out, but holding the keys doesn't spin it.
#[test]
fn slides_under_power() {
    let mut car = rolling(45.0);
    let mut slide = 0.0f32;
    run(&mut car, 3.0, |_, c| {
        slide = slide.min(c.sideslip().to_degrees());
        Input { steer: 1.0, ..GO }
    });
    in_range(
        "tail out, full throttle at 45 km/h, degrees",
        -slide,
        7.0,
        35.0,
    );
    let mut calm = 0.0;
    run(&mut car, 3.0, |t, c| {
        if c.sideslip().abs() > 0.05 || c.yaw_rate().abs() > 0.1 {
            calm = t
        }
        NONE
    });
    in_range("  straight again after letting go, s", calm, 0.1, 1.5);
}

#[test]
fn handbrake_turn_recovers() {
    let mut car = rolling(80.0);
    let mut slide = 0.0f32;
    run(&mut car, 0.7, |_, c| {
        slide = slide.min(c.sideslip().to_degrees());
        Input {
            steer: 1.0,
            handbrake: true,
            ..NONE
        }
    });
    let mut calm = 0.0;
    run(&mut car, 4.0, |t, c| {
        slide = slide.min(c.sideslip().to_degrees());
        if c.sideslip().abs() > 0.05 {
            calm = t
        }
        NONE
    });
    in_range(
        "handbrake at 80 km/h, tail out, degrees",
        -slide,
        12.0,
        60.0,
    );
    in_range("  straight again after letting go, s", calm, 0.3, 2.5);
    in_range("  still going forward, km/h", car.speed() * 3.6, 15.0, 80.0);
}

/// Left, right, straight: a swerve must not turn into a spin.
#[test]
fn swerves() {
    for kmh in [80.0, 120.0] {
        let mut car = rolling(kmh);
        let mut slide = 0.0f32;
        run(&mut car, 4.0, |t, c| {
            slide = slide.max(c.sideslip().abs().to_degrees());
            let steer = if t < 0.6 {
                -1.0
            } else if t < 1.2 {
                1.0
            } else {
                0.0
            };
            Input {
                steer,
                ..hold(c, kmh)
            }
        });
        println!("a swerve at {kmh} km/h");
        in_range("  most sideslip, degrees", slide, 0.5, 16.0);
        in_range(
            "  still turning at the end, degrees/s",
            car.yaw_rate().abs().to_degrees(),
            0.0,
            1.0,
        );
    }
}

/// Lifting off in a bend tucks the nose in, but doesn't throw the tail out.
#[test]
fn lifts_in_a_bend() {
    let mut car = rolling(90.0);
    run(&mut car, 1.5, |_, c| Input {
        steer: 1.0,
        ..hold(c, 90.0)
    });
    let mut slide = 0.0f32;
    run(&mut car, 1.5, |_, c| {
        slide = slide.max(c.sideslip().abs().to_degrees());
        Input { steer: 1.0, ..STOP }
    });
    in_range(
        "braking hard in a bend, sideslip, degrees",
        slide,
        0.5,
        20.0,
    );
}

/// How far the tail comes out, by speed, for each way of provoking it.
#[test]
fn slides_by_speed() {
    println!("tail out, degrees:   full throttle   brake in bend   handbrake dab   lift");
    for kmh in [50.0, 70.0, 90.0, 110.0] {
        let most = |after: &dyn Fn(f32) -> Input| {
            let mut car = rolling(kmh);
            run(&mut car, 1.2, |_, c| Input {
                steer: 1.0,
                ..hold(c, kmh)
            });
            let mut slide = 0.0f32;
            run(&mut car, 2.0, |t, c| {
                slide = slide.max(-c.sideslip().to_degrees());
                Input {
                    steer: 1.0,
                    ..after(t)
                }
            });
            (slide, car)
        };
        let power = most(&|_| GO).0;
        let brake = most(&|_| STOP).0;
        let hand = most(&|t| Input {
            handbrake: t < 0.35,
            ..GO
        })
        .0;
        let lift = most(&|_| NONE).0;
        println!("{kmh:14} km/h {power:12.1} {brake:15.1} {hand:15.1} {lift:9.1}");
        assert!(power < 40.0 && brake < 25.0 && hand < 60.0 && lift < 12.0);
    }
}
