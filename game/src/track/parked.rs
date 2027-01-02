//! The visitors' cars in the yard behind the stand: the simple shapes of the others' cars on the road,
//! joined into a few meshes, as none of them ever moves.

use crate::{car_body::Parts, look::NOT_MIRRORED, world::TheTrack};
use bevy::{camera::visibility::RenderLayers, mesh::Mesh, prelude::*};
use road::{
    Road,
    lap::yard::{Parked, parked},
};

/// Metres along the track whose cars are one mesh.
const TOGETHER: f32 = 64.0;

/// Where one stands on the ground.
fn stands(road: &Road, car: &Parked) -> Transform {
    let frame = road.at(car.s);
    let right = Vec3::new(frame.right.x, 0.0, frame.right.z).normalize();
    let mut at = frame.pos - right * car.left;
    at.y = road.height(at.x, at.z) + 0.03;
    let along = Transform::from_translation(at).looking_to(frame.fwd.with_y(0.0), Vec3::Y);
    along.with_rotation(along.rotation * Quat::from_rotation_y(car.turn))
}

pub fn park(
    mut commands: Commands,
    (track, parts): (Res<TheTrack>, Res<Parts>),
    mut meshes: ResMut<Assets<Mesh>>,
    mut plain: ResMut<Assets<StandardMaterial>>,
) {
    let paint = plain.add(StandardMaterial {
        perceptual_roughness: 0.3,
        ..default()
    });
    let all: Vec<_> = parked().collect();
    for part in all.chunk_by(|a, b| (a.s / TOGETHER).floor() == (b.s / TOGETHER).floor()) {
        // Counted from the first, as the card's numbers are fine only near zero.
        let origin = stands(&track.road, &part[0]).translation;
        let mut joined: Option<Mesh> = None;
        for car in part {
            let Some(mesh) = meshes.get(parts.whole(car.looks)) else {
                continue;
            };
            let at = stands(&track.road, car);
            let car = mesh
                .clone()
                .transformed_by(at.with_translation(at.translation - origin));
            match &mut joined {
                None => joined = Some(car),
                Some(all) => all.merge(&car).expect("they're all made alike"),
            }
        }
        if let Some(joined) = joined {
            commands.spawn((
                Mesh3d(meshes.add(joined)),
                MeshMaterial3d(paint.clone()),
                track.lies * Transform::from_translation(origin),
                RenderLayers::layer(NOT_MIRRORED),
            ));
        }
    }
}
