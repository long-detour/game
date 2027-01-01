//! The pickup beside the coupe: heavier, softer, and pushing from far down; but not one that
//! throws a newcomer off the road.
//! `cargo test -p car --test pickup -- --nocapture` prints the numbers.

mod track;

use car::{COUPE, Car, Input, Make, PICKUP};
use track::{GO, NONE, STOP, hold, in_range, rolling_in, run, start_in};

/// Seconds from standing still to this many km/h.
fn to(make: &'static Make, kmh: f32) -> f32 {
    let mut car = start_in(make);
    let mut time = 0.0;
    run(&mut car, 20.0, |t, c| {
        if c.speed() * 3.6 < kmh {
            time = t;
        }
        GO
    });
    time
}

#[test]
fn it_pulls() {
    in_range("0-50 km/h, s", to(&PICKUP, 50.0), 1.8, 3.4);
    in_range("0-100 km/h, s", to(&PICKUP, 100.0), 5.0, 8.0);
    let mut car = start_in(&PICKUP);
    let (mut squat, mut gears) = (0.0f32, vec![]);
    run(&mut car, 60.0, |t, c| {
        if t < 3.0 {
            squat = squat.max(c.forward().y.asin().to_degrees());
        }
        if gears.last() != Some(&c.gear) {
            gears.push(c.gear);
            let kmh = c.speed() * 3.6;
            println!(
                "   gear {} at {t:.1} s, {kmh:.0} km/h, {:.0} rpm",
                c.gear, c.rpm
            );
        }
        GO
    });
    in_range("nose up when pulling away, degrees", squat, 0.9, 3.5);
    in_range("top speed, km/h", car.speed() * 3.6, 185.0, 235.0);
    assert!(gears.windows(2).all(|g| g[1] > g[0]), "it hunts: {gears:?}");
}

/// At an easy pace the big engine turns slowly, where the small one already sings.
#[test]
fn it_is_calm_on_the_road() {
    let rpm = |make, kmh| {
        let mut car = rolling_in(make, kmh);
        run(&mut car, 6.0, |_, c| hold(c, kmh));
        car.rpm
    };
    for kmh in [60.0, 90.0, 120.0] {
        let (pickup, coupe) = (rpm(&PICKUP, kmh), rpm(&COUPE, kmh));
        println!("{kmh} km/h: {pickup:.0} rpm, the coupe {coupe:.0}");
        assert!(pickup < coupe * 0.9 && pickup > PICKUP.idle);
    }
}

#[test]
fn it_brakes() {
    let mut car = rolling_in(&PICKUP, 100.0);
    let (from, mut dive, mut far) = (car.pos, 0.0f32, 0.0f32);
    // Held on, it backs up once it stands.
    run(&mut car, 5.0, |_, c| {
        far = far.max((c.pos - from).length());
        dive = dive.max(-c.forward().y.asin().to_degrees());
        STOP
    });
    in_range("100-0 km/h, m", far, 36.0, 52.0);
    in_range("nose down when braking, degrees", dive, 1.3, 4.0);
}

/// The right key held, then the same with each way of provoking it, at every speed a newcomer has.
#[test]
fn it_stays_on_its_wheels() {
    println!("km/h   grip, g   roll   tail out: held   throttle   brake   handbrake   lift");
    for kmh in [50.0, 70.0, 90.0, 110.0, 140.0] {
        let turned = |after: &dyn Fn(f32, &Car) -> Input| {
            let mut car = rolling_in(&PICKUP, kmh);
            let (mut slide, mut lean, mut grip) = (0.0f32, 0.0f32, 0.0);
            run(&mut car, 3.2, |t, c| {
                slide = slide.max(-c.sideslip().to_degrees());
                lean = lean.max((c.rot * glam::Vec3::X).y.asin().to_degrees());
                let steer = Input {
                    steer: 1.0,
                    ..hold(c, kmh)
                };
                if t < 1.2 {
                    grip = c.yaw_rate() * c.speed() / 9.81;
                    return steer;
                }
                Input {
                    steer: 1.0,
                    ..after(t - 1.2, c)
                }
            });
            (slide, lean, grip)
        };
        let (held, lean, grip) = turned(&|_, c| hold(c, kmh));
        let power = turned(&|_, _| GO).0;
        let brake = turned(&|_, _| STOP).0;
        let hand = turned(&|t, _| Input {
            handbrake: t < 0.35,
            ..GO
        })
        .0;
        let lift = turned(&|_, _| NONE).0;
        println!(
            "{kmh:4} {grip:9.2} {lean:6.1} {held:16.1} {power:10.1} {brake:7.1} {hand:11.1} {lift:6.1}"
        );
        assert!((0.75..1.1).contains(&grip) && (2.5..7.5).contains(&lean));
        assert!(held < 9.0 && power < 40.0 && brake < 25.0 && hand < 60.0 && lift < 12.0);
    }
}

/// Asked for it, the tail comes round; let go, and it's straight again.
#[test]
fn its_tail_comes_out_and_back() {
    let mut car = rolling_in(&PICKUP, 45.0);
    let mut slide = 0.0f32;
    run(&mut car, 3.0, |_, c| {
        slide = slide.max(-c.sideslip().to_degrees());
        Input { steer: 1.0, ..GO }
    });
    in_range(
        "full throttle at 45 km/h, tail out, degrees",
        slide,
        8.0,
        38.0,
    );
    let mut calm = 0.0;
    run(&mut car, 4.0, |t, c| {
        if c.sideslip().abs() > 0.05 || c.yaw_rate().abs() > 0.1 {
            calm = t;
        }
        NONE
    });
    in_range("  straight again after letting go, s", calm, 0.1, 2.0);
}

/// Left, right, straight: a swerve must not turn into a spin.
#[test]
fn it_swerves() {
    for kmh in [80.0, 120.0] {
        let mut car = rolling_in(&PICKUP, kmh);
        let mut slide = 0.0f32;
        run(&mut car, 4.0, |t, c| {
            slide = slide.max(c.sideslip().abs().to_degrees());
            let steer = [-1.0, 1.0].get((t / 0.6) as usize).copied();
            Input {
                steer: steer.unwrap_or(0.0),
                ..hold(c, kmh)
            }
        });
        in_range("most sideslip in a swerve, degrees", slide, 0.5, 18.0);
        let turning = car.yaw_rate().abs().to_degrees();
        in_range("  still turning at the end, degrees/s", turning, 0.0, 1.5);
    }
}
