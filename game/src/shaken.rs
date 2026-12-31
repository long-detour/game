//! A tree that you run into shakes, and drops some of its leaves. The physics knows nothing of it:
//! to a car a tree is a post.

use crate::{
    dents::Shards,
    drive::{Drive, DriveSet},
    world::TheRoad,
};
use bevy::prelude::*;
use road::{Kind, Road};
use std::f32::consts::TAU;

pub struct ShakenPlugin;

impl Plugin for ShakenPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Shaken>()
            .add_systems(Update, shake.after(DriveSet));
    }
}

/// The tree that was hit last. `plants.wesl` bends it.
#[derive(Resource, Default)]
pub struct Shaken {
    root: Vec3,
    /// The way it was pushed, as far as it goes at most, metres at a height of 6 m.
    push: Vec2,
    age: f32,
}

/// A blow slower than this doesn't shake one, m/s.
const SOFT: f32 = 2.0;
/// How far the hardest one goes, metres at a height of 6 m.
const FAR: f32 = 0.45;
/// Times it goes to and fro in a second, and seconds until most of it is over.
const SWINGS: f32 = 1.7;
const CALMS: f32 = 0.8;

impl Shaken {
    /// For the shader: where it stands, and how far it leans now.
    pub fn lean(&self) -> [f32; 4] {
        let now = self.push * (self.age * SWINGS * TAU).sin() * (-self.age / CALMS).exp();
        [self.root.x, self.root.z, now.x, now.y]
    }

    fn hit(&mut self, root: Vec3, way: Vec3, speed: f32) {
        self.root = root;
        self.push = way.xz().normalize_or(Vec2::Y) * FAR * (speed / 14.0).min(1.0);
        self.age = 0.0;
    }

    fn pass(&mut self, dt: f32) {
        if self.push != Vec2::ZERO {
            self.age += dt;
            if self.age > CALMS * 7.0 {
                self.push = Vec2::ZERO;
            }
        }
    }
}

/// The tree that touches a car here, if one does.
fn tree(road: &Road, car: Vec3) -> Option<(Vec3, Kind)> {
    let mile = road.placed(road.index_of(car.z));
    let trees = mile
        .props()
        .iter()
        .filter(|prop| matches!(prop.kind, Kind::Pine | Kind::Broadleaf));
    trees
        .map(|prop| (mile.origin + prop.pos, prop.kind))
        .filter(|(at, _)| at.xz().distance_squared(car.xz()) < 3.2 * 3.2)
        .min_by(|a, b| {
            let far = |at: Vec3| at.xz().distance_squared(car.xz());
            far(a.0).total_cmp(&far(b.0))
        })
}

fn shake(
    time: Res<Time>,
    (drive, road): (Res<Drive>, Res<TheRoad>),
    mut shaken: ResMut<Shaken>,
    mut shards: Shards,
    mut before: Local<f32>,
) {
    shaken.pass(time.delta_secs());
    let car = &drive.car;
    let blow = car.thump;
    let struck = blow > SOFT && blow > *before + 1.0;
    *before = blow;
    if !struck {
        return;
    }
    let Some((root, kind)) = tree(&road.0, car.pos) else {
        return;
    };
    shaken.hit(root, root - car.pos, blow);
    // A pine holds on to more of its own.
    let throws = if kind == Kind::Pine { 2 } else { 4 };
    for i in 0..throws {
        let (sin, cos) = (i as f32 * TAU / throws as f32 + root.x).sin_cos();
        let out = Vec3::new(cos, 0.0, sin);
        let from = root + out * 1.3 + Vec3::Y * (4.2 + 0.9 * i as f32);
        shards.leaves(from, out * 1.2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::TheRoad;
    use robot::crash::Kind as Crash;

    #[test]
    fn a_crash_finds_its_tree_and_the_tree_calms_down() {
        let road = TheRoad::default();
        let (mut drive, mut others) =
            Drive::before_crash(Crash::Tree, 300.0, &road).expect("a tree to hit");
        let mut shaken = Shaken::default();
        for _ in 0..(6.0 / car::STEP) as u32 {
            drive.decide(&others, &road);
            drive.step(&mut others, &road);
            if drive.car.thump > SOFT && shaken.push == Vec2::ZERO {
                let (root, _) = tree(&road.0, drive.car.pos).expect("it hit a tree");
                shaken.hit(root, root - drive.car.pos, drive.car.thump);
                // Forward, the way the car went.
                assert!(shaken.push.dot(drive.car.forward().xz()) > 0.0);
                break;
            }
        }
        let mut most = 0.0f32;
        for _ in 0..60 {
            shaken.pass(1.0 / 60.0);
            most = most.max(Vec2::new(shaken.lean()[2], shaken.lean()[3]).length());
        }
        assert!((0.05..FAR).contains(&most), "{most} m");
        for _ in 0..360 {
            shaken.pass(1.0 / 60.0);
        }
        assert_eq!(&shaken.lean()[2..], &[0.0, 0.0]);
    }
}
