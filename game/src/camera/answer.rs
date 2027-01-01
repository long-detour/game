//! How soon a car answers a key, and the camera after it: the same drive as was measured on a game
//! that feels right. 105 km/h on a straight, full right for 0.7 s.

use super::*;
use car::{Input, STEP};

/// Seconds after the key goes down, and there: how fast the car turns (degrees/s), how far it has
/// turned, and how far the camera has.
const HIS: [(f32, f32, f32, f32); 8] = [
    (0.06, 6.0, 0.1, 0.0),
    (0.11, 14.0, 0.7, 0.1),
    (0.20, 26.0, 2.4, 0.4),
    (0.31, 40.0, 6.0, 1.4),
    (0.40, 44.0, 10.0, 3.3),
    (0.70, 43.0, 22.0, 12.0),
    (0.76, 38.0, 26.0, 15.0),
    (0.95, 8.0, 30.0, 22.0),
];

fn answer(make: &'static car::Make) -> Vec<(f32, f32, f32)> {
    let road = TheRoad(road::Road::track());
    let f = road.0.at(4_850.0);
    let mut car = Car::of(make, f.pos, f.fwd, f.up);
    let mut rig = Rig::default();
    let (mut now, mut from) = (-9.0f32, None);
    let mut seen = vec![];
    let yaw = |way: Vec3| way.x.atan2(-way.z).to_degrees();
    for frame in 0.. {
        for _ in 0..(1.0 / 60.0 / STEP).round() as usize {
            let slow = car.speed() * 3.6 < 105.0;
            if now < 0.0 && !slow && from.is_none() {
                now = 0.0;
            }
            let steer = f32::from((0.0..0.7).contains(&now));
            let throttle = f32::from(slow);
            car.step(
                &Input {
                    steer,
                    throttle,
                    ..Input::default()
                },
                &road,
            );
            now += STEP;
        }
        let (at, turned) = car.model();
        let pose = Transform::from_translation(at).with_rotation(turned);
        let (place, _) = rig.step(&car, pose, View::Chase, 1.0 / 60.0, &road);
        let ways = (yaw(car.forward()), yaw(*place.forward()));
        if now < 0.0 {
            assert!(frame < 2000, "it never gets to 105 km/h");
            continue;
        }
        let from = *from.get_or_insert(ways);
        let rate = car.yaw_rate().to_degrees().abs();
        seen.push((rate, (ways.0 - from.0).abs(), (ways.1 - from.1).abs()));
        if now > 1.0 {
            return seen;
        }
    }
    seen
}

#[test]
fn it_answers_at_once_and_the_camera_waits() {
    for (name, make) in [
        ("coupe", &car::COUPE),
        ("pickup", &car::PICKUP),
        ("race car", &car::RACER),
    ] {
        let seen = answer(make);
        println!("{name}:   after   turns at (his)   turned (his)   camera (his)");
        for (t, rate, turned, view) in HIS {
            let (r, c, v) = seen[((t * 60.0) as usize).min(seen.len() - 1)];
            println!(
                "  {t:.2} s  {r:5.1} ({rate:4.1})  {c:5.1} ({turned:4.1})  {v:5.1} ({view:4.1})"
            );
        }
    }
}
