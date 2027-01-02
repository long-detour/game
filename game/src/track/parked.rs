//! The visitors' cars in the yard behind the stand: the simple shapes of the others' cars on the road.
//! They share those meshes, so they take no memory of their own, and the card draws equal ones at once.

use crate::{car_body::Parts, look::NOT_MIRRORED};
use bevy::{camera::visibility::RenderLayers, prelude::*};
use road::{
    Road,
    lap::yard::{Parked, parked},
};

/// Where one stands on the ground.
fn stands(road: &Road, car: &Parked) -> Transform {
    let frame = road.at(car.s);
    let right = Vec3::new(frame.right.x, 0.0, frame.right.z).normalize();
    let mut at = frame.pos - right * car.left;
    at.y = road.height(at.x, at.z) + 0.03;
    let along = Transform::from_translation(at).looking_to(frame.fwd.with_y(0.0), Vec3::Y);
    along.with_rotation(along.rotation * Quat::from_rotation_y(car.turn))
}

/// About where they all are.
pub fn middle(road: &Road) -> Vec3 {
    let (mut sum, mut many) = (Vec3::ZERO, 0.0);
    for car in parked() {
        sum += stands(road, &car).translation;
        many += 1.0;
    }
    sum / many
}

pub fn paint(plain: &mut Assets<StandardMaterial>) -> Handle<StandardMaterial> {
    plain.add(StandardMaterial {
        perceptual_roughness: 0.3,
        ..default()
    })
}

pub fn park(
    commands: &mut Commands,
    road: &Road,
    parts: &Parts,
    paint: &Handle<StandardMaterial>,
    lies: Transform,
) -> Vec<Entity> {
    let park = |car: Parked| {
        let car = commands.spawn((
            Mesh3d(parts.whole(car.looks).clone()),
            MeshMaterial3d(paint.clone()),
            lies * stands(road, &car),
            RenderLayers::layer(NOT_MIRRORED),
        ));
        car.id()
    };
    parked().map(park).collect()
}
