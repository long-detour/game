//! The woods along the side road: dark and close in the middle, open where it leaves the long road and
//! where the race track comes into sight.

use super::{HALF, SHOULDER};
use crate::{
    Kind, Prop, Road, Way,
    built::aged,
    noise::{hash, noise, smoothstep},
};
use glam::{Vec2, Vec3};

/// From one tree to the next, before each goes a little astray.
const GRID: f32 = 6.5;
/// Metres past the gravel: where the first may stand, and how deep the wood goes.
const VERGE: f32 = 3.6;
const DEEP: f32 = 58.0;
/// Metres along, after its beginning and before its end, where nothing stands yet and where all does.
const OPENS: (f32, f32) = (40.0, 220.0);
const ENDS: (f32, f32) = (60.0, 260.0);
/// The long road keeps its own verge, and the lap plants its own trees up to so far from its middle.
const LONG: f32 = 28.0;
const LAP: f32 = 92.0;
/// From what stands there already.
const APART: f32 = 3.4;

/// Whether a place belongs to the side road's woods, trees or not: no others are planted there.
pub fn wooded(world: &Road, x: f32, z: f32) -> bool {
    let Some(long) = world.side_length() else {
        return false;
    };
    let (s, lateral) = world.nearest_on(Way::Side, x, z);
    lateral.abs() < HALF + SHOULDER + VERGE + DEEP
        && (OPENS.0..long - ENDS.1).contains(&s)
        && world.nearest_on(Way::Lap, x, z).1.abs() >= LAP
}

/// What grows there in one of the first round's miles, in that mile's own coordinates.
pub fn planted(world: &Road, index: i64) -> Vec<Prop> {
    let Some(long) = world.side_length() else {
        return vec![];
    };
    let mile = world.placed(index);
    let (from, to) = (mile.origin.z, mile.origin.z + mile.end().z);
    let (low, high) = reach(world, long);
    let (z0, z1) = (low.y.max(to), high.y.min(from));
    let flat = |p: Vec3| Vec2::new(p.x, p.z);
    let there: Vec<Vec2> = mile
        .props()
        .iter()
        .map(|p| flat(p.pos + mile.origin))
        .filter(|p| p.cmpgt(low).all() && p.cmplt(high).all())
        .collect();
    let mut all = vec![];
    for row in (z0 / GRID).floor() as i32..=(z1 / GRID).ceil() as i32 {
        for column in (low.x / GRID).floor() as i32..=(high.x / GRID).ceil() as i32 {
            let dice = |k: u32| hash(column, row, 40 + k);
            let p = (Vec2::new(column as f32, row as f32) + Vec2::new(dice(0), dice(1))) * GRID;
            if !(z0..z1).contains(&p.y) {
                continue;
            }
            let Some(kind) = grows(world, long, p, dice) else {
                continue;
            };
            if there.iter().any(|q| q.distance(p) < APART) {
                continue;
            }
            all.push(Prop {
                kind,
                pos: Vec3::new(p.x, world.height(p.x, p.y), p.y) - mile.origin,
                yaw: dice(5) * 61.0,
                scale: aged(kind, dice(6)),
                variety: dice(7),
            });
        }
    }
    all
}

/// The land the woods may cover, x and z.
fn reach(world: &Road, long: f32) -> (Vec2, Vec2) {
    let places = (0..=(long / 20.0) as i32).map(|i| world.on(Way::Side, i as f32 * 20.0).pos);
    let (low, high) = places.fold((Vec2::MAX, Vec2::MIN), |(low, high), p| {
        let p = Vec2::new(p.x, p.z);
        (low.min(p), high.max(p))
    });
    (low - DEEP - 10.0, high + DEEP + 10.0)
}

fn grows(world: &Road, long: f32, p: Vec2, dice: impl Fn(u32) -> f32) -> Option<Kind> {
    let (s, lateral) = world.nearest_on(Way::Side, p.x, p.y);
    let out = lateral.abs() - HALF - SHOULDER - VERGE;
    if !(0.0..DEEP).contains(&out) {
        return None;
    }
    let share =
        smoothstep(OPENS.0, OPENS.1, s) * (1.0 - smoothstep(long - ENDS.1, long - ENDS.0, s));
    // Glades here and there, and thinner towards its back, where nobody looks.
    let patch = noise(p / 85.0, 41) * 0.7 + noise(p / 31.0, 42) * 0.3;
    // Clumps of a few trees, with room between them.
    let clump = 0.35 + 0.65 * smoothstep(-0.35, 0.1, noise(p / 15.0, 43));
    let back = 1.0 - 0.6 * smoothstep(25.0, DEEP, out);
    let dense = share * smoothstep(-0.45, 0.0, patch) * clump * back;
    if dice(2) > dense * 0.95 {
        return None;
    }
    let lap = world.nearest_on(Way::Lap, p.x, p.y).1.abs();
    if lap < LAP || world.nearest(p.x, p.y).1.abs() < LONG {
        return None;
    }
    let pick = dice(3);
    // Bushes and young firs at the edge, where light falls in.
    let low = 0.16 + 0.5 * (1.0 - smoothstep(4.0, 13.0, out));
    Some(match dice(4) {
        bush if bush < low => Kind::Bush,
        _ if pick < 0.78 => Kind::Pine,
        _ => Kind::Broadleaf,
    })
}
