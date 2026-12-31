//! What every mile must have, or the next one won't fit and the car may get stuck.

use glam::{Quat, Vec3};
use road::{HALF_WIDTH, Kind, MILE, Road, SHOULDER, Surface, cafe};

fn each_mile(road: &Road) -> impl Iterator<Item = (i64, String)> {
    (0..road.len() as i64).map(|i| (i, road.placed(i).mile.name.clone()))
}

#[test]
fn ends_level_straight_and_facing_the_same_way() {
    let road = Road::default();
    for (i, name) in each_mile(&road) {
        for s in [0.0, 1.0, 15.0, MILE - 15.0, MILE - 0.1] {
            let f = road.at(i as f32 * MILE + s);
            assert!(
                f.fwd.distance(Vec3::NEG_Z) < 0.01,
                "{name} at {s} m goes {}: lefts and rights must cancel out",
                f.fwd
            );
        }
    }
}

#[test]
fn never_turns_back() {
    let road = Road::default();
    for (i, name) in each_mile(&road) {
        for m in 0..MILE as i32 {
            let f = road.at(i as f32 * MILE + m as f32);
            assert!(
                f.fwd.z < -0.3,
                "{name} at {m} m turns more than 72 degrees off course"
            );
        }
    }
}

#[test]
fn no_gap_or_step() {
    let road = Road::default();
    let mut before = road.at(-20.0);
    let mut s = -20.0f32;
    while s < road.len() as f32 * MILE + 50.0 {
        s += 0.25;
        let f = road.at(s);
        let moved = f.pos.distance(before.pos);
        assert!(
            (moved - 0.25).abs() < 0.01,
            "the road is as steep as a ramp: {}. `grades` are percent; 10 is a lot",
            road.name_of(s)
        );
        assert!(
            f.fwd.distance(before.fwd) < 0.01,
            "a corner instead of a bend: {}. Give that bend a larger `radius`, or a smaller `angle`",
            road.name_of(s)
        );
        for lateral in [-4.5, -3.0, 0.0, 3.0, 4.5] {
            let p = f.pos + f.right * lateral;
            let g = road.ground(p.x, p.z);
            assert!(
                (g.height - p.y).abs() < 0.03,
                "the land is {:.2} m off the road's edge, {lateral} m to the side: {}. If another test failed too, begin with that one",
                g.height - p.y,
                road.name_of(s)
            );
        }
        before = f;
    }
}

#[test]
fn nearest_finds_the_way_back() {
    let road = Road::default();
    for i in 0..400 {
        let s = i as f32 * 7.9;
        for lateral in [-30.0, -8.0, 0.0, 5.0, 25.0] {
            let f = road.at(s);
            let flat = Vec3::new(f.right.x, 0.0, f.right.z).normalize();
            let p = f.pos + flat * lateral;
            let (found, across) = road.nearest(p.x, p.z);
            assert!(
                (found - s).abs() < 0.1 && (across - lateral).abs() < 0.05,
                "{s} {lateral}: {found} {across}"
            );
        }
    }
}

#[test]
fn land_has_no_cliffs_and_no_cracks() {
    let road = Road::default();
    for i in 0..road.len() as i32 * 160 {
        let s = i as f32 * 10.0 + 3.0;
        for lateral in (-40..=40).map(|d| d as f32 * 2.0) {
            let p = road.beside(s, lateral);
            let g = road.ground(p.x, p.z);
            assert!(
                g.normal.y > 0.6,
                "a cliff {lateral} m to the side: {}. Make `land` gentler there",
                road.name_of(s)
            );
            for step in [Vec3::X * 0.1, Vec3::Z * 0.1] {
                let there = road.height(p.x + step.x, p.z + step.z);
                assert!(
                    (there - p.y).abs() < 0.2,
                    "a crack in the land {lateral} m to the side: {}. `land` jumps there",
                    road.name_of(s)
                );
            }
        }
    }
}

#[test]
fn nothing_stands_on_the_road() {
    let road = Road::default();
    let mut solids = vec![];
    let mut s = 0.0;
    while s < road.len() as f32 * MILE {
        let p = road.at(s).pos;
        road.solids_near(p.x, p.z, HALF_WIDTH + SHOULDER, &mut solids);
        assert!(
            solids.is_empty(),
            "something stands on the road: {}. {solids:?}",
            road.name_of(s)
        );
        assert_eq!(road.ground(p.x, p.z).surface, Surface::Asphalt);
        s += 1.0;
    }
}

#[test]
fn road_stays_dry() {
    let road = Road::default();
    for (i, name) in each_mile(&road) {
        let Some(water) = road.placed(i).water() else {
            continue;
        };
        for m in 0..MILE as i32 {
            let y = road.at(i as f32 * MILE + m as f32).pos.y;
            assert!(y > water + 0.8, "{name} is under water at {m} m");
        }
    }
}

/// Whoever writes the next mile shouldn't have to know which one comes before or after it.
#[test]
fn any_mile_fits_after_any_other() {
    let pick = |i: usize| road::miles::all().swap_remove(i);
    let count = road::miles::all().len();
    for (a, b) in (0..count).flat_map(|a| (0..count).map(move |b| (a, b))) {
        let road = Road::new(vec![pick(a), pick(b)]);
        for join in [MILE, 2.0 * MILE] {
            let (before, after) = (road.at(join - 0.01), road.at(join + 0.01));
            assert!(before.pos.distance(after.pos) < 0.03 && before.up.distance(after.up) < 0.002);
            let z = before.pos.z;
            for x in (-90..=90).map(|x| before.pos.x + x as f32 * 10.0) {
                let step = road.height(x, z + 0.05) - road.height(x, z - 0.05);
                assert!(
                    step.abs() < 0.15,
                    "miles {} and {}: a step of {step:.2} m in the land, {:.0} m to the side",
                    a + 1,
                    b + 1,
                    x - before.pos.x
                );
            }
        }
    }
}

/// A storm is over at both ends of its mile, comes gradually, and only there is standing water.
#[test]
fn storms() {
    let road = Road::default();
    let mut storms = 0;
    for i in 0..road.len() as i64 {
        let start = i as f32 * MILE;
        assert_eq!(road.storm(start), 0.0);
        assert_eq!(road.storm(start + MILE - 0.1), 0.0);
        let there: Vec<f32> = (0..MILE as i32)
            .map(|m| road.storm(start + m as f32))
            .collect();
        assert!(there.windows(2).all(|w| (w[1] - w[0]).abs() < 0.03));
        storms += usize::from(there.contains(&1.0));
        for puddle in road.placed(i).puddles() {
            assert!(road.storm(start + puddle.s) > 0.3, "a puddle on a dry road");
            assert!(puddle.lateral.abs() < HALF_WIDTH);
            assert!(road.puddle(start + puddle.s, puddle.lateral) > 0.99);
        }
    }
    assert!(storms > 0);
}

/// Whoever leaves the road by a little should scrape along the rail, not run into it.
#[test]
fn rails_swing_in_slowly() {
    let road = Road::default();
    for (i, name) in each_mile(&road) {
        let mile = road.placed(i);
        for line in mile.rail_lines() {
            // How far from the road's middle, a point a metre.
            let far: Vec<(f32, f32)> = line
                .iter()
                .map(|p| {
                    let p = *p + mile.origin;
                    let (s, lateral) = road.nearest(p.x, p.z);
                    (s, lateral.abs())
                })
                .collect();
            for pair in far.windows(5) {
                let (from, to) = (pair[0], pair[4]);
                let angle = ((from.1 - to.1) / (to.0 - from.0)).atan().to_degrees();
                assert!(
                    angle < 14.0,
                    "{name}: the rail at {:.0} m swings in by {angle:.0} degrees",
                    from.0
                );
            }
        }
    }
}

#[test]
fn a_cafe_stands_level_and_its_walls_hold() {
    let road = Road::default();
    let mut houses = 0;
    for (index, name) in each_mile(&road) {
        let mile = road.placed(index);
        for prop in mile.props().iter().filter(|p| p.kind == Kind::Cafe) {
            houses += 1;
            let at = |x: f32, z: f32| {
                mile.origin + prop.pos + Quat::from_rotation_y(prop.yaw) * Vec3::new(x, 0.0, z)
            };
            // Its front looks at the road, and the ground is level under it and before it.
            let out = |p: Vec3| mile.lateral(p.x, p.z).abs();
            assert!(out(at(0.0, 5.0)) < out(at(0.0, 0.0)) - 4.9, "{name}");
            for (x, z) in [
                (-5.5, -6.0),
                (5.5, -6.0),
                (-5.5, 0.0),
                (5.5, 0.0),
                (0.0, 7.0),
            ] {
                let p = at(x, z);
                let off = road.height(p.x, p.z) - at(0.0, 0.0).y;
                assert!(off.abs() < 0.06, "{name}: {off} m at {x}, {z}");
            }
            // All along the walls there's something in the way, and in the door nothing.
            let blocked = |x: f32, z: f32| {
                let p = at(x, z);
                let mut near = vec![];
                road.solids_near(p.x, p.z, 0.3, &mut near);
                near.iter().any(|solid| solid.wall)
            };
            for i in 0..=22 {
                let x = -5.5 + 0.5 * i as f32;
                assert!(blocked(x, -6.0), "{name}: the back at {x}");
                let door = x > cafe::DOOR.0 + 0.3 && x < cafe::DOOR.1 - 0.3;
                assert_eq!(blocked(x, 0.0), !door, "{name}: the front at {x}");
            }
        }
    }
    assert!(houses > 0);
}
