//! The boat, its jetty, and the way to the lighthouse.

use super::*;
use crate::walk::legs::{Place, Wish};

/// Every mile with water has one, afloat, near enough to walk to, and with land beside it.
#[test]
fn it_lies_where_you_can_get_in() {
    let road = Road::default();
    let mut boats = 0;
    for mile in 0..road.len() as i64 {
        let found = home(&road, mile);
        assert_eq!(found.is_some(), road.placed(mile).water().is_some());
        let Some(float) = found else { continue };
        boats += 1;
        let away = road.nearest(float.at.x, float.at.z).1.abs();
        let s = road.nearest(float.at.x, float.at.z).0;
        println!("mile {}: {away:.0} m from {s:.0}, {}", mile + 1, float.at);
        assert!((10.0..200.0).contains(&away));
        assert!(depth(&road, float.at) > 0.2);
        let jetty = jetty(&road, &float).expect("a jetty to it");
        println!("  a jetty of {:.1} m", jetty.long());
        assert!(
            jetty.top(float.at, 0.8).is_none(),
            "the boat is in the jetty"
        );
        let boat = Boat {
            float,
            jetty: Some(jetty),
            lies: true,
            ..default()
        };
        let land = boat.landing(&road).expect("land to step on");
        assert!(land.y > float.at.y + 0.3, "one gets out with wet feet");
        walks_out(&road, &boat, &jetty);
    }
    assert!(boats >= 2);
}

/// Along the jetty with dry feet, and at its end one can get in.
fn walks_out(road: &Road, boat: &Boat, jetty: &Jetty) {
    let along = jetty.along();
    let start = jetty.from - along * 1.5;
    let mut legs = Legs {
        at: start.with_y(road.height(start.x, start.z)),
        yaw: (-along.x).atan2(-along.z),
        stands: true,
        ..default()
    };
    let (ground, water) = (TheRoad::default(), Some(boat.float.at.y));
    for _ in 0..600 {
        let place = Place {
            ground: &ground,
            water,
            cars: &[],
            jetty: Some(*jetty),
        };
        let on = Wish {
            to: Vec2::Y,
            ..default()
        };
        legs.step(1.0 / 60.0, on, &place);
        assert!(legs.at.y > boat.float.at.y, "wet feet at {}", legs.at);
        if boat.near(&legs) {
            return;
        }
    }
    panic!("got no farther than {}", legs.at);
}

/// From where it lies to every lighthouse, at the oars, and out on the island.
#[test]
fn rows_to_the_lighthouse() {
    let road = Road::default();
    for mile in 0..road.len() as i64 {
        let placed = road.placed(mile);
        let mut props = placed.props().iter();
        let Some(tower) = props.find(|p| p.kind == road::Kind::Lighthouse) else {
            continue;
        };
        let tower = placed.origin + tower.pos;
        let mut float = home(&road, mile).unwrap();
        let mut seconds = 0.0;
        while float.at.distance(tower) > 32.0 && seconds < 240.0 {
            let to = (tower - float.at).with_y(0.0).normalize();
            let right = -float.ahead().cross(to).y;
            let wish = Wish {
                to: Vec2::new((right * 2.0).clamp(-1.0, 1.0), 1.0),
                ..default()
            };
            float.step(1.0 / 30.0, wish, |p| depth(&road, p));
            seconds += 1.0 / 30.0;
        }
        // On until it touches the ground.
        for _ in 0..300 {
            let ahead = Wish {
                to: Vec2::Y,
                ..default()
            };
            float.step(1.0 / 30.0, ahead, |p| depth(&road, p));
        }
        println!("rowed to the lighthouse in {seconds:.0} s");
        assert!(seconds < 150.0, "stuck at {}", float.at);
        let boat = Boat {
            float,
            lies: true,
            ..default()
        };
        let land = boat.landing(&road).expect("land to step on");
        assert!(land.distance(tower) < 40.0);
    }
}
