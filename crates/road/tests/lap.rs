//! The race track. `cargo test -p road --test lap -- --nocapture` prints it.

use glam::Vec2;
use road::{Road, Surface};

#[test]
fn it_closes_on_itself_without_a_corner() {
    let road = Road::track();
    let length = road.lap().unwrap().length();
    println!("{length:.1} m round");
    assert!((5000.0..5300.0).contains(&length));
    let (mut low, mut high, mut steep, mut tight) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    let mut turned = 0.0;
    for i in 0..(length * 2.0) as i32 {
        let s = i as f32 * 0.5;
        let (a, b) = (road.at(s), road.at(s + 0.5));
        assert!((a.pos.distance(b.pos) - 0.5).abs() < 0.03, "a gap at {s}");
        assert!(a.fwd.dot(b.fwd) > 0.998, "a corner at {s}");
        assert!(
            (a.half_width - b.half_width).abs() < 0.2,
            "a step in the edge at {s}"
        );
        assert!(a.half_width * a.curvature.abs() < 0.9, "it folds at {s}");
        (low, high) = (low.min(a.pos.y), high.max(a.pos.y));
        (steep, tight) = (steep.max(a.grade.abs()), tight.max(a.curvature.abs()));
        turned += a.curvature * 0.5;
    }
    println!(
        "from {low:.0} to {high:.0} m, {:.1} % at most, tightest {:.1} m, turned {:.0} degrees",
        steep * 100.0,
        1.0 / tight,
        turned.to_degrees()
    );
    assert!(steep < 0.13 && (1.0 / tight) > 11.0);
    assert!((turned.to_degrees() - 360.0).abs() < 4.0);
    assert!(road.at(-10.0).pos.distance(road.at(length - 10.0).pos) < 0.01);
}

#[test]
fn every_place_knows_where_on_the_lap_it_is() {
    let road = Road::track();
    let length = road.lap().unwrap().length();
    for i in 0..1700 {
        let s = i as f32 * 3.0 + 0.4;
        let frame = road.at(s);
        for side in [-0.99, -0.4, 0.0, 0.6, 0.99, 1.3] {
            let lateral = side * frame.half_width;
            let p = frame.pos + frame.right * lateral;
            let (found, right) = road.nearest(p.x, p.z);
            let off = (found - s).abs();
            assert!(off.min(length - off) < 0.3, "{s}, {lateral}: {found}");
            assert!((right - lateral).abs() < 0.1, "{s}, {lateral}: {right}");
            let ground = road.ground(p.x, p.z);
            assert!(
                (ground.height - p.y).abs() < 0.05,
                "{s}, {lateral}: {}",
                ground.height - p.y
            );
            let kerb = road.lap().unwrap().edges(s).kerb[0] > 0.1;
            assert!(kerb || (ground.surface == Surface::Asphalt) == (side.abs() < 1.0));
        }
    }
}

/// No step anywhere a car can get to, where one part of the lap hands over to another.
#[test]
fn the_land_has_no_steps() {
    let road = Road::track();
    let mut worst = (0.0f32, Vec2::ZERO);
    for i in -230..130 {
        for j in -120..290 {
            let (x, z) = (i as f32 * 4.0, j as f32 * 4.0);
            let step = (road.height(x + 0.2, z) - road.height(x, z)).abs() / 0.2;
            if step > worst.0 {
                worst = (step, Vec2::new(x, z));
            }
        }
    }
    println!("steepest: {:.2} at {}", worst.0, worst.1);
    assert!(worst.0 < 0.9);
}

/// Room for the stand and the pits: as high as the track beside them.
#[test]
fn beside_the_start_it_is_level() {
    let road = Road::track();
    for i in -32..23 {
        let s = i as f32 * 10.0;
        for lateral in [-41.0, -20.0, 20.0, 49.0] {
            let up = road.beside(s, lateral).y - road.at(s).pos.y;
            assert!(up.abs() < 0.25, "{s}, {lateral}: {up}");
        }
    }
}
