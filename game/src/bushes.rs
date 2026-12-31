//! Bushes that the car brushes through: leaves fly, it rustles, and a gamepad feels it. The car isn't
//! slowed, so a crash that's watched again goes the same way.

use crate::{
    dents::Shards,
    drive::{Drive, DriveSet},
    sound::Around,
    world::TheRoad,
};
use bevy::prelude::*;
use car::Car;
use road::Kind;

pub struct BushesPlugin;

impl Plugin for BushesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Brushed>()
            .add_systems(Update, brush.after(DriveSet));
    }
}

/// How hard twigs beat against the car just now, 0 to 1.
#[derive(Resource, Default)]
pub struct Brushed(pub f32);

/// In the world: where it stands, and half its width.
#[derive(Clone, Copy)]
struct Bush {
    at: Vec3,
    half: f32,
}

/// Slower than this only bends a few twigs, m/s.
const SLOW: f32 = 1.5;

fn touches(car: &Car, bush: &Bush) -> bool {
    let arm = bush.at - car.pos;
    // Most are far away.
    if arm.length_squared() > 16.0 {
        return false;
    }
    let local = (car.rot.inverse() * arm).abs();
    local.x < 0.85 + bush.half && local.z < 2.15 + bush.half
}

fn brush(
    time: Res<Time>,
    (drive, road): (Res<Drive>, Res<TheRoad>),
    (mut around, mut brushed): (ResMut<Around>, ResMut<Brushed>),
    mut shards: Shards,
    mut here: Local<(Option<i64>, Vec<Bush>)>,
    mut inside: Local<Vec<usize>>,
) {
    brushed.0 *= (-time.delta_secs() / 0.12).exp();
    let car = &drive.car;
    let (mile, bushes) = &mut *here;
    let now = road.0.index_of(car.pos.z);
    if *mile != Some(now) {
        *mile = Some(now);
        inside.clear();
        let placed = road.0.placed(now);
        let all = placed.props().iter().filter(|prop| prop.kind == Kind::Bush);
        *bushes = all
            .map(|prop| Bush {
                at: placed.origin + prop.pos,
                half: 0.45 * prop.scale,
            })
            .collect();
    }
    inside.retain(|&i| touches(car, &bushes[i]));
    let speed = car.vel.length();
    if speed < SLOW {
        return;
    }
    for (i, bush) in bushes.iter().enumerate() {
        if !touches(car, bush) || inside.contains(&i) {
            continue;
        }
        inside.push(i);
        let hard = (speed / 16.0).min(1.0);
        let from = bush.at + Vec3::Y * bush.half * 1.4;
        for part in [0.35, 0.7] {
            shards.leaves(from, car.vel * part + Vec3::Y * (0.8 + 2.0 * hard));
        }
        around.smash.leaves = around.smash.leaves.max(hard);
        around.smash.right = (car.rot.inverse() * (bush.at - car.pos)).x.clamp(-1.0, 1.0);
        brushed.0 = brushed.0.max(hard);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bush_is_touched_beside_the_door_and_not_across_the_road() {
        let car = Car::new(Vec3::ZERO, Vec3::NEG_Z, Vec3::Y);
        let at = |x, z| Bush {
            at: Vec3::new(x, 0.0, z),
            half: 0.45,
        };
        assert!(touches(&car, &at(1.2, 0.5)) && touches(&car, &at(0.0, -2.4)));
        assert!(!touches(&car, &at(1.6, 0.0)) && !touches(&car, &at(0.0, 3.2)));
    }
}
