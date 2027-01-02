//! The trees round the race track. It closes on itself, so they don't come and go with the slabs of the
//! long road: all of them are planted before the first picture. Near ones become models as ever.

use super::{BUSH, FIR, Garden, Nursery, OAK, YOUNG, grow, leaves::unit};
use crate::{
    look::ground::SLAB,
    world::{ComesAgain, TheRoad, TheTrack},
};
use bevy::{platform::collections::HashMap, prelude::*};
use road::{
    Road, Way,
    lap::{Bank, CREST},
};
use std::f32::consts::TAU;

/// The race track's trees are kept by slab as well, counted from here: they stay, and don't come and go
/// with the land.
pub const LAPS: i32 = 1_000_000;

/// From one tree to the next, before each goes a little astray; and how far past the lap they go.
const APART: f32 = 6.8;
const PAST: f32 = 260.0;
/// Trees in so large a square have their far pictures together: fewer draws, more behind you.
const PLOT: f32 = 400.0;
/// Metres past the asphalt where the first may stand, and behind the rail, which swings out behind a
/// bed of gravel by no more than so much.
const CLEAR: f32 = 26.0;
const BEHIND: f32 = 11.5;
const FURTHEST: f32 = 15.0;
/// How deep the wood is where it stands beside the track; and past what nobody sees any more of it.
const DEEP: f32 = 45.0;
const HIDDEN: f32 = 120.0;
/// How thick a wood is where its tall trees begin: 0.06 is its very edge.
const RAGGED: f32 = 0.2;
/// None of them this near to the middle of the side road. Behind the track's dense front the side road
/// has its own wood, and they leave room for it.
const ASIDE: f32 = 9.0;
/// Metres of a birch's bare trunk that are below the ground.
const DEEPER: f32 = 2.4;

/// Where nothing grows: the stand and the pits, from and to along the lap, and how far to each side.
fn built_up(s: f32, length: f32, lateral: f32) -> bool {
    let s = if s > length * 0.5 { s - length } else { s };
    // One drives in there.
    if s.abs() < 18.0 && (-170.0..0.0).contains(&lateral) {
        return true;
    }
    // Where the straight ends on its left there's a stand across it.
    let to = if lateral < 0.0 { 425.0 } else { 400.0 };
    let deep = match lateral {
        // The yard behind the stand.
        left if left < 0.0 => 86.0,
        // Past the garages the wood comes up to the paddock.
        _ if s > 182.0 => 44.0,
        _ => 62.0,
    };
    (-470.0..to).contains(&s) && lateral.abs() < deep
}

/// Soft patches some `wide` metres across, 0 to 1.
fn patches(p: Vec2, wide: f32) -> f32 {
    let q = p / wide;
    let (cell, f) = (q.floor(), q.fract_gl());
    let f = f * f * (3.0 - 2.0 * f);
    let at = |x: i32, y: i32| {
        let c = cell.as_ivec2() + IVec2::new(x, y);
        unit(c.x as u32, c.y as u32 ^ 0x5A5A)
    };
    let (near, far) = (at(0, 0).lerp(at(1, 0), f.x), at(0, 1).lerp(at(1, 1), f.x));
    near.lerp(far, f.y)
}

/// What grows there, if anything: its species, and how large it is.
fn grows(road: &Road, p: Vec2, by: impl Fn(u32) -> f32) -> Option<(usize, f32)> {
    let lap = road.lap()?;
    let (s, lateral) = road.nearest(p.x, p.y);
    if built_up(s, lap.length(), lateral) {
        return None;
    }
    // A bank to sit on has a stand on top, and nothing in its way.
    let bare = Bank::at(s, lateral.signum()).is_some_and(|bank| !bank.wooded);
    if bare && lateral.abs() < CREST + 32.0 {
        return None;
    }
    let out = lateral.abs() - road.at(s).half_width - CLEAR;
    if !(0.0..HIDDEN + FURTHEST).contains(&out) {
        return None;
    }
    let rail = lap.barrier(s, lateral.signum()).map_or(0.0, f32::abs);
    let out = out.min(lateral.abs() - rail - BEHIND);
    if !(0.0..HIDDEN).contains(&out) {
        return None;
    }
    let wood = patches(p, 130.0) * 0.7 + patches(p + 900.0, 47.0) * 0.3;
    // Dense where it faces the track; thinner behind, where nobody sees between the trunks.
    let dense = if out < DEEP { 0.9 } else { 0.35 };
    if wood < 0.06 || by(1) > dense || (wood < RAGGED && out > DEEP) {
        return None;
    }
    // Bushes and young firs at the edge and a few rows in: no light falls through under the crowns.
    // And where a wood thins out only those: a tall tree by itself is a crown in the air from afar, as
    // its trunk is too thin to be seen.
    let under = match out {
        _ if wood < RAGGED => 1.0,
        out if out < 10.0 => 0.45,
        _ => 0.3,
    };
    if out < DEEP && by(2) < under {
        let bush = by(3) < 0.75;
        return Some(if bush {
            (BUSH + usize::from(by(4) < 0.4), 1.2 + 0.8 * by(5))
        } else {
            (YOUNG, 0.6 + 0.7 * by(5))
        });
    }
    // One kind and one height, as a planted wood has them: a dark wall. A few firs, in patches.
    let firs = patches(p + 400.0, 90.0);
    let species = match by(6) {
        x if x < (firs - 0.7) * 1.5 => FIR + usize::from(by(7) < 0.7),
        _ => OAK,
    };
    // Behind they're thin and lower: one that looked over the others would hang in the sky, its trunk too
    // thin to be seen from afar.
    let tall = if out < DEEP { 1.1 } else { 0.92 };
    Some((species, tall + 0.15 * by(8)))
}

/// Whether the side road, or its own wood, is where a tree of the lap's would stand in the world.
fn on_side_road(world: &Road, there: Vec3) -> bool {
    world.side_length().is_some()
        && (world.nearest_on(Way::Side, there.x, there.z).1.abs() < ASIDE
            || road::side::wooded(world, there.x, there.z))
}

pub fn plant(
    mut commands: Commands,
    (world, track): (Res<TheRoad>, Option<Res<TheTrack>>),
    nursery: Res<Nursery>,
    mut garden: ResMut<Garden>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let Some(track) = track else { return };
    let road = &track.road;
    let Some(lap) = road.lap() else { return };
    let places = (0..(lap.length() / 10.0) as i32).map(|i| road.at(i as f32 * 10.0).pos.xz());
    let (low, high) = places.fold((Vec2::MAX, Vec2::MIN), |(low, high), p| {
        (low.min(p - PAST), high.max(p + PAST))
    });
    let (low, high) = ((low / APART).as_ivec2(), (high / APART).as_ivec2());
    let mut plots: HashMap<IVec2, grow::Plot> = HashMap::default();
    for i in low.x..high.x {
        for j in low.y..high.y {
            let by = |salt: u32| unit((i * 7919 + j) as u32, salt + 500);
            let astray = Vec2::new(by(20), by(21)) * 0.8;
            let p = (IVec2::new(i, j).as_vec2() + astray) * APART;
            let Some((species, scale)) = grows(road, p, by) else {
                continue;
            };
            let there = track.lies * Vec3::new(p.x, 0.0, p.y);
            if on_side_road(&world.0, there) {
                continue;
            }
            let y = world.0.height(there.x, there.z);
            let p = there.xz();
            let plot = (p / PLOT).floor().as_ivec2();
            let middle = (plot.as_vec2() + 0.5) * PLOT;
            let plot = plots
                .entry(plot)
                .or_insert_with(|| grow::Plot::at(Vec3::new(middle.x, 0.0, middle.y), &nursery));
            let tint = ((0.71 + 0.19 * by(9)) * 100.0).floor();
            // A dull day: as much light for all, and less at their feet.
            // The tall ones stand deeper, for their leaves to begin near the grass: no sky under a wood.
            let deep = if species == OAK { DEEPER } else { 0.2 };
            let foot = Vec3::new(p.x, y - deep, p.y);
            plot.stand(
                species,
                foot,
                (scale, by(10) * TAU),
                (tint, [1.0, 0.55, 1.0]),
            );
        }
    }
    for (_, plot) in plots {
        let (middle, plants, sheets) = plot.grown();
        let far = grow::pictures(
            middle,
            [&sheets].into_iter(),
            &nursery,
            &mut meshes,
            &mut commands,
        );
        for picture in far {
            commands.entity(picture).insert(ComesAgain);
        }
        // `near::come_near` looks for them by their slab.
        for plant in plants {
            let slab = (-plant.at.translation.z / SLAB).floor() as i32;
            garden.slabs.entry(slab + LAPS).or_default().0.push(plant);
        }
    }
}

/// Those that `near::come_near` puts there go along too, into the next round of the miles.
pub fn go_along(In(by): In<Option<Vec3>>, mut commands: Commands, mut garden: ResMut<Garden>) {
    let Some(by) = by else { return };
    let ours = |slab: i32| slab > LAPS / 2;
    for (_, one) in garden.near.extract_if(|(slab, _), _| ours(*slab)) {
        commands.entity(one.entity).despawn();
    }
    let slabs: Vec<_> = garden.slabs.extract_if(|slab, _| ours(*slab)).collect();
    for mut plant in slabs.into_iter().flat_map(|(_, (plants, _))| plants) {
        plant.at.translation += by;
        let slab = (-plant.at.translation.z / SLAB).floor() as i32;
        garden.slabs.entry(slab + LAPS).or_default().0.push(plant);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A few thousand, and none of them where a car gets to.
    #[test]
    fn trees_stand_clear_of_the_track() {
        let road = Road::track();
        let mut many = 0;
        for i in -240..240 {
            for j in -240..240 {
                let p = Vec2::new(i as f32, j as f32) * APART;
                let by = |salt| unit((i * 7919 + j) as u32, salt + 500);
                if grows(&road, p, by).is_some() {
                    let (s, lateral) = road.nearest(p.x, p.y);
                    assert!(lateral.abs() > road.at(s).half_width + 20.0);
                    let rail = road.lap().unwrap().barrier(s, lateral.signum());
                    assert!(rail.is_none_or(|rail| lateral.abs() > rail.abs() + 11.0));
                    many += 1;
                }
            }
        }
        println!("{many} trees");
        assert!((1500..12000).contains(&many), "{many}");
    }
}
