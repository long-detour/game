//! Hazard lights: on whoever stops to help, whoever was hit, and you while you stand there after a
//! crash. Who that is, `crates/traffic` knows.

use super::parts::Material;
use crate::{
    dents::{Battered, Lamp, Metal},
    traffic::Others,
};
use bevy::{light::NotShadowCaster, prelude::*};

/// Seconds from one blink to the next: slower than a flash that could hurt anybody.
const EVERY: f32 = 0.8;

/// The four small lamps at a car's corners. They're only drawn while they shine.
#[derive(Component)]
pub struct Blinker;

pub fn blinker(mesh: &Handle<Mesh>, material: &Material) -> impl Bundle {
    (
        Blinker,
        Lamp,
        Metal,
        Mesh3d(mesh.clone()),
        MeshMaterial3d(material.clone()),
        NotShadowCaster,
        Visibility::Hidden,
    )
}

pub fn blink(
    time: Res<Time>,
    others: Res<Others>,
    cars: Query<&Battered>,
    mut lamps: Query<(&ChildOf, &mut Visibility), With<Blinker>>,
) {
    for (car, mut visible) in &mut lamps {
        let Ok(car) = cars.get(car.parent()) else {
            continue;
        };
        let hazard = match car.who {
            None => others.0.you_need_help(),
            Some(who) => others.0.others[who].hazard(),
        };
        // No two cars blink in time.
        let beat = time.elapsed_secs() / EVERY + car.who.map_or(0.0, |who| 0.37 * (who + 1) as f32);
        visible.set_if_neq(if hazard && beat.fract() < 0.5 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}
