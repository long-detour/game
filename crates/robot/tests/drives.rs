//! The robot drives every mile. `cargo test -p robot -- --nocapture` prints how it went.

use car::{Car, STEP};
use glam::Vec3;
use road::{HALF_WIDTH, MILE, Road, Way};
use robot::{Report, Style, Track, drive, keys};

const LANE: f32 = HALF_WIDTH / 2.0;

/// Where on the road, for whoever wrote that mile.
fn at(s: f32) -> String {
    let road = Track::default().0;
    let place = road.name_of(s);
    if s < road.len() as f32 * MILE {
        return place;
    }
    // Mostly the last mile's doing, and the road's own tests say what.
    format!("{place}, just after the last mile. If a test of the road failed too, begin with that")
}

/// Every mile once, and on into the first one again, to cross each join.
fn whole_road(name: &str, style: Style) -> Report {
    let track = Track::default();
    let end = track.0.len() as f32 * MILE + 200.0;
    let report = drive(&track, 5.0, end, &style).unwrap_or_else(|why| panic!("{name}: {why}"));
    println!("{name}: {report:.2?}");
    report
}

fn nothing_wrong(r: &Report) {
    assert!(r.thump < 0.1, "hit something: {}", at(r.thump_at));
    assert!(
        r.flying < 0.05,
        "took off for {:.2} s: {}. The road falls away too suddenly there: less difference between two `grades`, or more metres between them",
        r.flying,
        at(r.flying_at)
    );
}

#[test]
fn easy_drive_stays_in_its_lane() {
    let style = Style {
        lane: LANE,
        top: 17.0,
        bends: 3.5,
        ..Style::default()
    };
    let r = whole_road("easy", style);
    nothing_wrong(&r);
    assert!(
        r.astray < 0.6,
        "{:.2} m out of its lane: {}. The bend may be too tight there, or come too soon after the last one",
        r.astray,
        at(r.astray_at)
    );
    assert!(
        r.slowest > 11.0,
        "slowed to {:.1} m/s: {}. A tighter bend than anybody wants to drive, or a steeper climb",
        r.slowest,
        at(r.slowest_at)
    );
}

#[test]
fn brisk_drive_stays_on_the_asphalt() {
    let style = Style {
        lane: LANE,
        top: 31.0,
        bends: 6.5,
        ..Style::default()
    };
    let r = whole_road("brisk", style);
    nothing_wrong(&r);
    assert!(
        r.room > 0.6,
        "{:.2} m from the edge: {}. A larger `radius` there helps",
        r.room,
        at(r.room_at)
    );
    assert!(r.fastest > 25.0, "only got to {:.1} m/s", r.fastest);
}

#[test]
fn all_of_the_width_is_clear() {
    std::thread::scope(|scope| {
        for lane in [-2.9, -1.0, 1.0, 2.9] {
            scope.spawn(move || {
                let style = Style {
                    lane,
                    top: 14.0,
                    bends: 3.0,
                    ..Style::default()
                };
                nothing_wrong(&whole_road(&format!("lane {lane}"), style));
            });
        }
    });
}

/// The pickup is heavier and holds a little less: the whole road must suit it as well.
#[test]
fn a_pickup_stays_on_the_asphalt() {
    let style = Style {
        way: road::Way::Long,
        make: &car::PICKUP,
        lane: LANE,
        top: 31.0,
        bends: 6.0,
    };
    let r = whole_road("pickup", style);
    nothing_wrong(&r);
    assert!(
        r.room > 0.5,
        "{:.2} m from the edge: {}",
        r.room,
        at(r.room_at)
    );
    assert!(r.fastest > 25.0, "only got to {:.1} m/s", r.fastest);
}

/// Left standing beside the road, anywhere, pointing any way, a person gets back on by
/// holding the throttle, or reverse when that doesn't help, and steering for the road.
#[test]
fn nowhere_beside_the_road_holds_the_car() {
    let track = Track::default();
    let all = track.0.len() as i32 * 1609 / 40;
    std::thread::scope(|scope| {
        for part in 0..3 {
            let track = &track;
            scope.spawn(move || {
                for i in (part..all).step_by(3) {
                    for side in [-1.0, 1.0] {
                        let s = i as f32 * 40.0 + 7.0;
                        let turn = [0.0, 1.2, -1.2, 3.0][(i as usize / 3) % 4];
                        get_back(track, s, side * 7.5, turn);
                    }
                }
            });
        }
    });
}

fn get_back(track: &Track, s: f32, lateral: f32, turn: f32) {
    let place = track.0.beside(s, lateral);
    let near = |reach| {
        let mut solids = vec![];
        track.0.solids_near(place.x, place.z, reach, &mut solids);
        !solids.is_empty()
    };
    // A car can't have come to stand in a tree or across a rail.
    if near(2.6) {
        return;
    }
    let f = track.0.at(s);
    let ground = track.0.ground(place.x, place.z);
    let forward = glam::Quat::from_rotation_y(turn) * f.fwd;
    let mut car = Car::new(place, forward, ground.normal);
    let style = Style {
        lane: LANE,
        top: 9.0,
        bends: 3.0,
        ..Style::default()
    };
    let (mut slow, mut reverse) = (0.0, 0.0);
    for _ in 0..(40.0 / STEP) as i32 {
        let mut input = keys(&car, &track.0, &style);
        if car.speed().abs() < 0.4 {
            slow += STEP;
        } else {
            slow = 0.0;
        }
        if slow > 1.5 {
            (slow, reverse) = (0.0, 2.2);
        }
        if reverse > 0.0 {
            reverse -= STEP;
            input.throttle = 0.0;
            input.brake = 1.0;
            input.steer = -input.steer;
        }
        car.step(&input, track);
        assert!(car.pos.is_finite(), "the physics blew up: {}", at(s));
        let (_, now) = track.0.nearest(car.pos.x, car.pos.z);
        if now.abs() < HALF_WIDTH - 0.5 && (car.rot * Vec3::Y).y > 0.9 {
            return;
        }
    }
    let (at, now) = track.0.nearest(car.pos.x, car.pos.z);
    panic!(
        "a car can't get back on the road. It began {lateral} m beside it, turned {turn}: {}. It's still {now:.1} m beside it: {}. Is there a ditch or a steep bank?",
        track.0.name_of(s),
        track.0.name_of(at)
    );
}

/// The check has to be able to fail: a rock in the lane must not go unnoticed.
#[test]
fn a_rock_on_the_road_is_noticed() {
    let mile = road::Mile::new("Blocked", "a test").place(road::Kind::Rock, 600.0, LANE);
    let track = Track(road::Road::new(vec![mile]));
    let style = Style {
        lane: LANE,
        top: 17.0,
        bends: 3.5,
        ..Style::default()
    };
    match drive(&track, 5.0, 900.0, &style) {
        Err(why) => assert!(why.contains("Blocked, 59"), "{why}"),
        Ok(report) => assert!(report.thump > 1.0, "drove through a rock: {report:?}"),
    }
}

/// From the long road up to the race track's gate, and how long that takes.
#[test]
fn it_drives_up_the_side_road() {
    let track = Track(Road::world());
    let length = track.0.side_length().unwrap();
    for (make, top) in [
        (&car::COUPE, 25.0),
        (&car::PICKUP, 22.0),
        (&car::RACER, 30.0),
    ] {
        let style = Style {
            make,
            way: Way::Side,
            lane: 0.0,
            top,
            bends: 4.0,
        };
        let r = drive(&track, 15.0, length - 8.0, &style).unwrap();
        println!(
            "{} kg: {:.0} s, {:.1} m from the middle at worst at {:.0} m, thump {:.1} at {:.0} m, {:.2} g, in the air {:.2} s",
            make.mass, r.seconds, r.astray, r.astray_at, r.thump, r.thump_at, r.heave, r.flying
        );
        assert!(r.astray < 2.0 && r.flying < 0.1);
    }
}
