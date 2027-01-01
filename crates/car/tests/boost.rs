//! The boost: a few seconds of push, then it fills up again.
mod track;
use car::{Car, Input};
use track::{FLAT, GO, NONE, STOP, in_range, rolling, run};

const BOOST: Input = Input { boost: true, ..GO };

fn gained(car: &mut Car, seconds: f32, input: Input) -> f32 {
    let before = car.speed();
    run(car, seconds, |_, _| input);
    (car.speed() - before) * 3.6
}

#[test]
fn it_pushes_much_harder() {
    let without = gained(&mut rolling(100.0), 3.0, GO);
    let with = gained(&mut rolling(100.0), 3.0, BOOST);
    in_range(
        "3 s of boost from 100 km/h, km/h more",
        with - without,
        35.0,
        65.0,
    );
}

#[test]
fn it_runs_out_and_fills_again() {
    let mut car = rolling(100.0);
    run(&mut car, 5.0, |_, _| BOOST);
    assert!(car.boost == 0.0, "after five seconds it's empty");
    // Holding the key on doesn't make it stutter.
    run(&mut car, 2.0, |_, _| BOOST);
    assert!(car.pushed == 0.0 && car.boost == 0.0);
    run(&mut car, 15.0, |_, _| NONE);
    assert!(car.boost == 1.0);
}

#[test]
fn not_while_braking() {
    let mut car = rolling(100.0);
    let both = Input {
        throttle: 1.0,
        boost: true,
        ..STOP
    };
    car.step(&both, &FLAT);
    run(&mut car, 1.0, |_, _| both);
    assert!(car.pushed < 0.01);
}
