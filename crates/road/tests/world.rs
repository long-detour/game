//! The long road and the race track in one land. `cargo test -p road --test world -- --nocapture`

use road::{Road, Surface, Way};

#[test]
fn the_lap_lies_in_the_land() {
    let (world, track) = (Road::world(), Road::track());
    for i in 0..2500 {
        let s = i as f32 * 2.0;
        let (here, alone) = (world.on(Way::Lap, s), track.at(s));
        for side in [-0.9, 0.0, 0.9] {
            let p = here.pos + here.right * here.half_width * side;
            let ground = world.ground(p.x, p.z);
            assert_eq!((ground.way, ground.surface), (Way::Lap, Surface::Asphalt));
            assert!(
                (ground.height - p.y).abs() < 0.06,
                "{s}: {}",
                ground.height - p.y
            );
            assert!((world.height(p.x, p.z) - p.y).abs() < 0.06);
            assert!(ground.normal.dot(here.up) > 0.9999, "{s}");
        }
        assert!((here.grade - alone.grade).abs() < 1e-6);
    }
}

/// The long road and its ditches are as they were, and the same again in the next round of the miles.
#[test]
fn the_long_road_stays_as_it_was() {
    let (world, before) = (Road::world(), Road::default());
    let end = before.len() as f32 * road::MILE;
    for i in 0..((end / 10.0) as i32) {
        for lateral in [-20.0, -4.0, 0.0, 3.0, 20.0] {
            let s = i as f32 * 10.0;
            let p = before.beside(s, lateral);
            assert_eq!(world.ground(p.x, p.z).way, Way::Long);
            assert_eq!(world.height(p.x, p.z), before.height(p.x, p.z), "{s}");
        }
    }
    let round = before.at(end).pos - before.at(0.0).pos;
    let start = world.on(Way::Lap, 0.0).pos + round;
    assert!((world.height(start.x, start.z) - start.y).abs() < 0.1);
}

/// No step where the two lands meet, and no slope a wood couldn't stand on.
#[test]
fn the_lands_meet_without_a_step() {
    let (world, before) = (Road::world(), Road::default());
    let (mut steep, mut moved, mut seam) = ((0.0f32, 0.0, 0.0), 0.0f32, vec![]);
    for i in -225..-15 {
        for j in 130..320 {
            let (x, z) = (i as f32 * 8.0, j as f32 * -8.0);
            let here = world.height(x, z);
            let slope = [(0.5, 0.0), (0.0, 0.5)]
                .map(|(dx, dz)| (world.height(x + dx, z + dz) - here).abs() * 2.0);
            let slope = slope[0].hypot(slope[1]);
            // The lap's own land has slopes of its own: see `tests/lap.rs`.
            let ground = world.ground(x, z);
            let own = ground.way == Way::Lap && ground.lateral.abs() < 120.0;
            if !own && here != before.height(x, z) {
                seam.push(slope);
                moved = moved.max((here - before.height(x, z)).abs());
                if slope > steep.0 {
                    steep = (slope, x, z);
                }
            }
        }
    }
    seam.sort_by(f32::total_cmp);
    println!(
        "{} places moved, by up to {moved:.0} m; slopes: half under {:.0} %, one in a hundred over {:.0} %, steepest {:.0} % at {:.0}, {:.0}",
        seam.len(),
        seam[seam.len() / 2] * 100.0,
        seam[seam.len() * 99 / 100] * 100.0,
        steep.0 * 100.0,
        steep.1,
        steep.2
    );
    assert!(steep.0 < 1.0);
}
