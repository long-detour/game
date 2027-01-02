//! The visitors' cars in the yard behind the stand: the simple shapes of the others' cars on the road,
//! joined into a few meshes, as none of them ever moves.

use super::{behind, shape::unit};
use crate::{car_body::Parts, look::NOT_MIRRORED, world::TheRoad};
use bevy::{camera::visibility::RenderLayers, mesh::Mesh, prelude::*};
use road::Road;
use std::f32::consts::FRAC_PI_2;

/// How many of the places are taken.
const TAKEN: f32 = 0.55;
/// Metres along the track whose cars are one mesh.
const TOGETHER: f32 = 64.0;

/// Where each stands, and how it's counted from there on: its looks.
fn places(road: &Road) -> Vec<(f32, Transform, u32)> {
    let mut all = vec![];
    for (i, (s, out, turned)) in behind::places().enumerate() {
        let luck = |k: u32| unit(i as u32, k);
        if luck(91) > TAKEN {
            continue;
        }
        let frame = road.at(s);
        let right = Vec3::new(frame.right.x, 0.0, frame.right.z).normalize();
        let mut at = frame.pos - right * (out + 0.5 * (luck(92) - 0.5));
        at.y = road.height(at.x, at.z) + 0.03;
        // Nobody parks quite straight, and some back in.
        let back = if luck(93) < 0.3 { 2.0 } else { 0.0 };
        let way = if turned { 1.0 } else { -1.0 };
        let along = Transform::default().looking_to(frame.fwd.with_y(0.0), Vec3::Y);
        let turn = FRAC_PI_2 * (way + back) + 0.06 * (luck(94) - 0.5);
        let stands = Transform {
            translation: at,
            rotation: along.rotation * Quat::from_rotation_y(turn),
            ..default()
        };
        all.push((s, stands, (luck(95) * 1000.0) as u32));
    }
    all
}

pub fn park(
    mut commands: Commands,
    (road, parts): (Res<TheRoad>, Res<Parts>),
    mut meshes: ResMut<Assets<Mesh>>,
    mut plain: ResMut<Assets<StandardMaterial>>,
) {
    let paint = plain.add(StandardMaterial {
        perceptual_roughness: 0.3,
        ..default()
    });
    let all = places(&road.0);
    for part in all.chunk_by(|a, b| (a.0 / TOGETHER).floor() == (b.0 / TOGETHER).floor()) {
        // Counted from the first, as the card's numbers are fine only near zero.
        let origin = part[0].1.translation;
        let mut joined: Option<Mesh> = None;
        for (_, stands, looks) in part {
            let Some(car) = meshes.get(parts.whole(*looks)) else {
                continue;
            };
            let stands = stands.with_translation(stands.translation - origin);
            let car = car.clone().transformed_by(stands);
            match &mut joined {
                None => joined = Some(car),
                Some(all) => all.merge(&car).expect("they're all made alike"),
            }
        }
        if let Some(joined) = joined {
            commands.spawn((
                Mesh3d(meshes.add(joined)),
                MeshMaterial3d(paint.clone()),
                Transform::from_translation(origin),
                RenderLayers::layer(NOT_MIRRORED),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each has its place to itself, in the yard and not in the way from the gate.
    #[test]
    fn nobody_parks_in_anybody() {
        let all = places(&Road::track());
        assert!(all.len() > 40, "only {}", all.len());
        for (i, (s, a, _)) in all.iter().enumerate() {
            assert!(s.abs() > 9.0);
            for (_, b, _) in &all[i + 1..] {
                let apart = a.translation.distance(b.translation);
                assert!(apart > 2.2, "{apart} m from one to the next");
            }
        }
        println!("{} cars", all.len());
    }
}
