use super::waits::APART;
use super::*;
use crate::hitch::goal::Seat;
use crate::person::seen::{LONG, WIDE};
use road::HALF_WIDTH;
use std::f32::consts::PI;

const DT: f32 = 1.0 / 60.0;

fn someone(road: &Road) -> Hiker {
    (0..9).find_map(|k| Hiker::waits(road, k)).unwrap()
}

/// A car on the road at `s`, so far right of its middle.
fn car(road: &Road, s: f32, lateral: f32, speed: f32) -> Seen {
    let f = road.at(s);
    Seen {
        at: road.beside(s, lateral),
        turned: Quat::from_rotation_y(yaw_of(f.fwd)),
        going: f.fwd * speed,
    }
}

#[test]
fn they_stand_along_the_whole_road() {
    let road = Road::default();
    let lap = (road.len() as f32 * MILE / APART) as i32;
    let there: Vec<Hiker> = (0..lap).filter_map(|k| Hiker::waits(&road, k)).collect();
    for one in &there {
        println!("{:.0} m, to {:.0} m", one.s, one.to);
        assert!(one.to - one.s > RIDE && one.to - one.s < 2.0 * MILE);
        assert!(road.nearest(one.feet.at.x, one.feet.at.z).1 > HALF_WIDTH);
    }
    assert!(
        there.len() as i32 >= lap - 1,
        "only {} of {lap}",
        there.len()
    );
}

#[test]
fn they_get_in_and_out_again() {
    let road = Road::default();
    // However you stand: in the lane, on the verge, past them, and on the wrong side.
    for (by, lateral, wrong) in [
        (-3.0, 1.8, false),
        (-9.0, 2.6, false),
        (6.0, 1.8, false),
        (0.0, 2.2, true),
        (2.0, -1.8, false),
    ] {
        let mut one = someone(&road);
        let mut said = vec![];
        let mut you = car(&road, one.s + by, lateral, 0.0);
        if wrong {
            you.turned *= Quat::from_rotation_y(PI);
        }
        let mut seconds = 0.0;
        while one.does != Does::Rides {
            one.meet(&road, None, DT);
            one.live(&road, &you, (one.s + by, 0.0), DT);
            let p = you.within(one.feet.at);
            let inside = p.x.abs() < 0.85 && p.z > -2.0 && p.z < 2.1;
            assert!(!inside || one.aboard(), "walks through the car: {p}");
            said.extend(one.says);
            seconds += DT;
            assert!(seconds < 15.0, "{by}, {lateral}: {:?} at {p}", one.does);
        }
        println!("{by} m along, {lateral} m aside: in after {seconds:.1} s");
        // On the way, at 25 m/s, and then a stop where they want to go.
        let mut s = one.s;
        while s < one.to {
            s += 25.0 * DT;
            one.meet(&road, None, DT);
            one.live(&road, &car(&road, s, 1.8, 25.0), (s, 0.0), DT);
            said.extend(one.says);
            assert_eq!(one.does, Does::Rides);
        }
        let there = car(&road, s, 1.8, 0.0);
        for _ in 0..600 {
            one.meet(&road, None, DT);
            one.live(&road, &there, (s, 0.0), DT);
            said.extend(one.says);
        }
        assert_eq!((one.does, one.feet.fast), (Does::Stays, 0.0));
        assert!(road.nearest(one.feet.at.x, one.feet.at.z).1 > HALF_WIDTH);
        for says in [Says::Hello, Says::Chat(0), Says::Soon, Says::Bye] {
            assert!(said.contains(&says), "never said {says:?}: {said:?}");
        }
    }
}

#[test]
fn wherever_you_stop_they_find_a_place_to_stand() {
    let road = Road::default();
    // On either side, the wrong way round, across the road, and far out in the fields.
    for (lateral, turn) in [
        (1.8, 0.0),
        (-1.8, 0.0),
        (1.8, PI),
        (-1.8, PI),
        (0.0, 1.5),
        (0.0, -1.5),
        (45.0, 2.0),
    ] {
        let mut one = someone(&road);
        let s = one.s;
        let mut you = car(&road, s, lateral, 0.0);
        you.turned *= Quat::from_rotation_y(turn);
        one.does = Does::GetsOut(0.0);
        let mut seconds = 0.0;
        while one.does != Does::Stays || one.feet.fast > 0.0 || seconds < 2.0 {
            one.meet(&road, None, DT);
            one.live(&road, &you, (s, 0.0), DT);
            let before = one.feet.at;
            one.mind(&road, &you, DT);
            assert!(
                one.feet.at.distance(before) < 0.01,
                "pushed out of the car: {}",
                you.within(before)
            );
            seconds += DT;
            assert!(
                seconds < 15.0,
                "{lateral} m, {turn}: still walks, {}",
                you.within(one.feet.at)
            );
        }
        println!("{lateral} m, {turn}: stands after {seconds:.1} s");
        assert!(road.nearest(one.feet.at.x, one.feet.at.z).1.abs() > HALF_WIDTH);
    }
}

#[test]
fn after_a_crash_they_would_rather_walk() {
    let road = Road::default();
    let mut one = someone(&road);
    let s = one.s;
    one.does = Does::Rides;
    one.meet(&road, None, DT);
    one.live(&road, &car(&road, s, 1.8, 20.0), (s, 9000.0), DT);
    assert_eq!(one.says, Some(Says::Crash));
    for _ in 0..60 {
        one.meet(&road, None, DT);
        one.live(&road, &car(&road, s, 1.8, 0.0), (s, 9000.0), DT);
    }
    assert!(matches!(one.does, Does::GetsOut(_)));
}

#[test]
fn nobody_is_run_over() {
    let road = Road::default();
    for speed in [3.0, 8.0, 15.0, 25.0, 40.0, 60.0] {
        for aim in [-1.0, -0.5, 0.0, 0.03, 0.5, 1.0] {
            let mut one = someone(&road);
            let f = road.at(one.s);
            let start = one.feet.at + f.right * aim - f.fwd * 150.0;
            let mut you = car(&road, one.s, 0.0, speed);
            let (mut nearest, mut t, mut leap) = (f32::MAX, 0.0, 0.0f32);
            while t * speed < 170.0 {
                you.at = start + f.fwd * speed * t;
                let before = one.feet.at;
                one.meet(&road, None, DT);
                one.live(&road, &you, (one.s, 0.0), DT);
                one.mind(&road, &you, DT);
                leap = leap.max((one.feet.at - before).with_y(0.0).length() / DT);
                let p = you.within(one.feet.at);
                if p.z > LONG.0 && p.z < LONG.1 {
                    nearest = nearest.min(p.x.abs());
                }
                t += DT;
            }
            println!("{speed} m/s, {aim} m off: {nearest:.2} m from the middle, {leap:.1} m/s");
            assert!(nearest >= WIDE - 0.01 && leap < 7.5);
        }
    }
}

#[test]
fn they_greet_who_walks_up_and_wait_for_the_driver() {
    let road = Road::default();
    let mut one = someone(&road);
    let s = one.s;
    let you = car(&road, s - 4.0, 1.8, 0.0);
    let mut said = vec![];
    for i in 0..600 {
        // Up to them, and right on top of them.
        let feet = one.feet.at + Vec3::X * (5.0 - i as f32 * DT * 2.0).max(0.1);
        one.meet(&road, Some(feet), DT);
        said.extend(one.says);
        one.live(&road, &you, (s - 4.0, 0.0), DT);
        assert_eq!(one.does, Does::Waits, "gets in with nobody to drive");
    }
    assert_eq!(said, [Says::Meet]);
    for _ in 0..600 {
        one.meet(&road, None, DT);
        one.live(&road, &you, (s - 4.0, 0.0), DT);
    }
    assert_eq!(one.does, Does::Rides);
    // Once in, once out: the door is heard twice.
    let mut one = someone(&road);
    let mut doors = 0;
    for _ in 0..1200 {
        one.done |= one.does == Does::Rides;
        let before = one.aboard();
        one.meet(&road, None, DT);
        one.live(&road, &you, (s - 4.0, 0.0), DT);
        doors += u32::from(one.at_door(before));
    }
    assert_eq!((one.does, doors), (Does::Stays, 2));
}

#[test]
fn they_walk_to_the_fire_or_the_counter_and_sit() {
    let road = Road::default();
    let lap = 2 * (road.len() as f32 * MILE / APART) as i32;
    let all = (0..lap).filter_map(|k| Hiker::waits(&road, k));
    let mut seen = [0, 0];
    for mut one in all.filter(|one| one.goal.is_some()) {
        let goal = one.goal.unwrap();
        let house = crate::cafe::place(&road, road.index_at(goal.s));
        let you = car(&road, goal.s, 1.8, 0.0);
        one.does = Does::GetsOut(0.0);
        seen[usize::from(goal.what == Seat::Stool)] += 1;
        let (mut seconds, mut high) = (0.0, 0.0f32);
        while !one.sits() || seconds < 2.0 {
            one.meet(&road, None, DT);
            let before = one.feet.at;
            one.live(&road, &you, (goal.s, 0.0), DT);
            if seconds > 2.0 {
                assert!(
                    one.feet.at.distance(before) < 0.2,
                    "jumps at {}",
                    one.feet.at
                );
            }
            if let Some(house) = house.filter(|_| goal.what == Seat::Stool) {
                // In at the door, not through the wall.
                let home = house.compute_affine().inverse();
                let [a, b] = [before, one.feet.at].map(|p| home.transform_point3(p));
                let through = a.z > 0.0 && b.z <= 0.0;
                assert!(
                    !through || (2.6..3.5).contains(&b.x),
                    "through the wall at {b}"
                );
            }
            high = high.max(one.feet.at.y - road.height(one.feet.at.x, one.feet.at.z));
            seconds += DT;
            assert!(
                seconds < 90.0,
                "{:.0} m short",
                one.feet.at.distance(goal.seat())
            );
        }
        println!(
            "{:.0} m along: {:?} after {seconds:.0} s, {high:.1} m up on the way",
            goal.s, goal.what
        );
        assert!(one.feet.at.distance(goal.seat()) < 0.1);
        one.meet(&road, Some(one.feet.at + Vec3::X * 2.0), DT);
        assert_eq!(one.says, Some(Says::Join));
    }
    assert!(seen[0] > 1 && seen[1] > 0, "{seen:?}");
}

#[test]
fn when_it_sinks_they_stay_until_dry_land() {
    let road = Road::default();
    let mut one = someone(&road);
    let s = one.s;
    one.does = Does::Rides;
    let mut said = vec![];
    let there = car(&road, s, 30.0, 0.0);
    for i in 0..300 {
        one.meet(&road, None, DT);
        one.float(true, i > 100);
        said.extend(one.says);
        one.live(&road, &there, (s, 0.0), DT);
        assert_eq!(one.does, Does::Rides, "gets out into the lake");
    }
    assert_eq!(said, [Says::Wet]);
    // Put back on the road.
    let there = car(&road, s, 1.8, 0.0);
    for _ in 0..30 {
        one.meet(&road, None, DT);
        one.float(false, false);
        one.live(&road, &there, (s, 0.0), DT);
    }
    assert!(matches!(one.does, Does::GetsOut(_)));
}

#[test]
fn nobody_waits_on_the_race_track() {
    let track = Road::track();
    assert!((0..8).all(|k| Hiker::waits(&track, k).is_none()));
}
