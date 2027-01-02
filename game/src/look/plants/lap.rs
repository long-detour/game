//! The trees round the race track. It closes on itself, so they don't come and go with the slabs of the
//! long road: they come by plots, as the track itself does by pieces. Near ones become models as ever.

use super::{
    BUSH, FIR, Garden, Nursery, OAK, PINE, Plant, YOUNG, grow,
    leaves::{Sheet, unit},
};
use crate::{
    camera::MainCamera,
    drive::Drive,
    track::coming::{Eye, Pieces, SPENDS, WOOD},
    world::{TheRoad, TheTrack},
};
use bevy::{platform::time::Instant, prelude::*};
use road::{
    Road, Way,
    lap::{Bank, CREST},
};
use std::f32::consts::TAU;

/// The race track's trees are kept with the others, but by plot, and those are counted from here: they don't
/// come and go with the land.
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
/// How far from the middle of the straight the yard behind the stand goes.
const YARD: f32 = 86.0;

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
        left if left < 0.0 => YARD,
        // Past the garages the wood comes up to the paddock.
        _ if s > 182.0 => 44.0,
        _ => 62.0,
    };
    (-470.0..to).contains(&s) && lateral.abs() < deep
}

/// What one drives towards on the side road: the wood behind the stand's yard. Not the planted one of a
/// single kind, but pines, firs and a few birches of every age in groups, and the stand between them.
fn before_the_yard(p: Vec2, by: impl Fn(u32) -> f32) -> Option<(usize, f32)> {
    let group = patches(p + 300.0, 34.0) * 0.65 + patches(p + 1300.0, 15.0) * 0.35;
    if by(1) > ((group - 0.36) * 3.2).clamp(0.0, 0.85) {
        return None;
    }
    // The middle of a group has the tall ones, its edge what came up since.
    let inner = ((group - 0.36) * 3.0).clamp(0.0, 1.0);
    if by(2) > 0.3 + 0.55 * inner {
        return Some(match by(3) {
            x if x < 0.55 => (BUSH + usize::from(by(4) < 0.4), 0.9 + 0.9 * by(5)),
            _ => (YOUNG, 0.5 + 1.0 * by(5)),
        });
    }
    let species = match by(6) {
        x if x < 0.56 => PINE,
        x if x < 0.80 => FIR,
        _ => OAK,
    };
    Some((species, 0.72 + 0.25 * inner + 0.38 * by(8)))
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
    let along = if s > lap.length() * 0.5 {
        s - lap.length()
    } else {
        s
    };
    if lateral < -YARD && (-470.0..425.0).contains(&along) {
        return before_the_yard(p, by);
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

/// The wood, by plots: each comes while you drive up to it, as the track itself does.
#[derive(Resource)]
pub struct Wood {
    pieces: Pieces,
    /// Where each has its middle, in the first round of the miles, and its far pictures.
    plots: Vec<(Vec2, Vec<Entity>)>,
    growing: Option<Growing>,
}

/// One plot of it, row by row.
struct Growing {
    which: usize,
    /// The rows still to do, and from where to where each goes, in the lap's own places.
    rows: std::ops::Range<i32>,
    wide: std::ops::Range<i32>,
    grown: (Vec3, Vec<Plant>, Vec<Sheet>),
}

pub fn plan(mut commands: Commands, track: Option<Res<TheTrack>>) {
    let Some(track) = track else { return };
    let Some(lap) = track.road.lap() else { return };
    let lies = |p: Vec3| (track.lies * p).xz();
    let places =
        (0..(lap.length() / 10.0) as i32).map(|i| lies(track.road.at(i as f32 * 10.0).pos));
    let (low, high) = places.fold((Vec2::MAX, Vec2::MIN), |(low, high), p| {
        (low.min(p - PAST), high.max(p + PAST))
    });
    let (low, high) = (
        (low / PLOT).floor().as_ivec2(),
        (high / PLOT).ceil().as_ivec2(),
    );
    let (mut pieces, mut plots) = (Pieces::default(), vec![]);
    for (i, j) in (low.x..high.x).flat_map(|i| (low.y..high.y).map(move |j| (i, j))) {
        let middle = (IVec2::new(i, j).as_vec2() + 0.5) * PLOT;
        pieces.add(
            middle,
            if track.is_alone() {
                f32::INFINITY
            } else {
                WOOD
            },
        );
        plots.push((middle, vec![]));
    }
    commands.insert_resource(Wood {
        pieces,
        plots,
        growing: None,
    });
}

impl Wood {
    /// The plots that are there and no further than `metres` from this place.
    pub fn near(&self, at: Vec2, metres: f32) -> impl Iterator<Item = i32> {
        let there = self.plots.iter().enumerate();
        there
            .filter(move |(_, (middle, pictures))| {
                let out = (at - *middle).abs() - PLOT * 0.5;
                !pictures.is_empty() && out.max_element() < metres
            })
            .map(|(i, _)| LAPS + i as i32)
    }
}

impl Growing {
    fn new(which: usize, middle: Vec2, track: &TheTrack) -> Self {
        // The lap lies askew, so more than the plot is looked at.
        let back = track.lies.to_matrix().inverse();
        let own = back.transform_point3(Vec3::new(middle.x, 0.0, middle.y));
        let (own, half) = (own.xz() / APART, PLOT * 0.5 * track.askew() / APART + 2.0);
        let all = |at: f32| (at - half) as i32..(at + half) as i32;
        let middle = Vec3::new(middle.x, 0.0, middle.y);
        Self {
            which,
            rows: all(own.x),
            wide: all(own.y),
            grown: (middle, vec![], vec![]),
        }
    }

    /// Plants one row, and says whether that was the last. `round` is where the miles began again.
    fn step(&mut self, world: &Road, track: &TheTrack, nursery: &Nursery, round: Vec3) -> bool {
        let Some(i) = self.rows.next() else {
            return true;
        };
        let middle = self.grown.0.xz();
        let grown = std::mem::take(&mut self.grown);
        let mut plot = grow::Plot::again(grown, nursery);
        for j in self.wide.clone() {
            let by = |salt: u32| unit((i * 7919 + j) as u32, salt + 500);
            let astray = Vec2::new(by(20), by(21)) * 0.8;
            let p = (IVec2::new(i, j).as_vec2() + astray) * APART;
            let there = track.lies * Vec3::new(p.x, 0.0, p.y);
            let out = there.xz() - middle + PLOT * 0.5;
            if out.cmplt(Vec2::ZERO).any() || out.cmpge(Vec2::splat(PLOT)).any() {
                continue;
            }
            let Some((species, scale)) = grows(&track.road, p, by) else {
                continue;
            };
            if on_side_road(world, there) {
                continue;
            }
            let y = world.height(there.x, there.z);
            let tint = ((0.71 + 0.19 * by(9)) * 100.0).floor();
            // A dull day: as much light for all, and less at their feet.
            // The tall ones stand deeper, for their leaves to begin near the grass: no sky under a wood.
            let deep = if species == OAK { DEEPER } else { 0.2 };
            let foot = Vec3::new(there.x, y - deep, there.z);
            plot.stand(
                species,
                foot,
                (scale, by(10) * TAU),
                (tint, [1.0, 0.55, 1.0]),
            );
        }
        self.grown = plot.grown();
        let done = self.rows.is_empty();
        if done {
            self.grown.0 += round;
            for plant in &mut self.grown.1 {
                plant.at.translation += round;
            }
        }
        done
    }
}

pub fn grow_up(
    mut commands: Commands,
    (camera, drive): (Single<&Transform, With<MainCamera>>, Res<Drive>),
    (world, track): (Res<TheRoad>, Option<Res<TheTrack>>),
    nursery: Res<Nursery>,
    (wood, mut garden): (Option<ResMut<Wood>>, ResMut<Garden>),
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let (Some(mut wood), Some(track)) = (wood, track) else {
        return;
    };
    let Wood {
        pieces,
        plots,
        growing,
    } = &mut *wood;
    let begun = Instant::now();
    let eye = Eye::new(&world.0, &camera, &drive);
    let mut hurries = pieces.hurries(eye);
    for i in pieces.left(eye) {
        for picture in plots[i].1.drain(..) {
            commands.entity(picture).despawn();
        }
        garden.slabs.remove(&(LAPS + i as i32));
        growing.take_if(|one| one.which == i);
    }
    let round = world.0.began(drive.s);
    while hurries || begun.elapsed() < SPENDS {
        let Some(mut one) = growing.take() else {
            let Some(i) = pieces.next(if hurries { eye.near() } else { eye }) else {
                if std::mem::take(&mut hurries) {
                    continue;
                }
                break;
            };
            *growing = Some(Growing::new(i, plots[i].0, &track));
            continue;
        };
        if !one.step(&world.0, &track, &nursery, round) {
            *growing = Some(one);
            continue;
        }
        let (middle, plants, sheets) = one.grown;
        let sheets = [&sheets].into_iter();
        plots[one.which].1 = grow::pictures(middle, sheets, &nursery, &mut meshes, &mut commands);
        // `near::come_near` looks for them there.
        let plot = LAPS + one.which as i32;
        garden.slabs.insert(plot, (plants, vec![]));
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
