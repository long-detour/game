//! How soon a car answers a key. The same drive was measured on a game that feels right: 105 km/h on
//! a wet straight, full right for 0.7 s.

mod track;

use car::{COUPE, Input, PICKUP, RACER, STEP};
use track::*;

/// Seconds after the key goes down, and there: how fast the car turns, degrees/s, and how far it has.
const HIS: [(f32, f32, f32); 8] = [
    (0.06, 6.0, 0.1),
    (0.11, 14.0, 0.7),
    (0.20, 26.0, 2.4),
    (0.31, 40.0, 6.0),
    (0.40, 44.0, 10.0),
    (0.70, 43.0, 22.0),
    (0.76, 38.0, 26.0),
    (0.95, 8.0, 30.0),
];

#[test]
fn it_answers_at_once() {
    for (name, make) in [("coupe", &COUPE), ("pickup", &PICKUP), ("race car", &RACER)] {
        let mut car = rolling_in(make, 105.0);
        let (mut seen, mut turned) = (vec![], 0.0);
        run(&mut car, 1.0, |t, c| {
            turned += c.yaw_rate().to_degrees().abs() * STEP;
            seen.push((c.yaw_rate().to_degrees().abs(), turned));
            Input {
                steer: f32::from(t < 0.7),
                ..Input::default()
            }
        });
        println!("{name}: after, turns at (his), has turned (his)");
        let quick = if name == "race car" { 0.8 } else { 0.15 };
        for (t, rate, far) in HIS {
            let (r, f) = seen[((t / STEP) as usize).min(seen.len() - 1)];
            println!("  {t:.2} s  {r:5.1} ({rate:4.1})  {f:5.1} ({far:4.1})");
            assert!(t > 0.7 || r >= quick * rate - 0.5, "it answers late");
        }
    }
}
