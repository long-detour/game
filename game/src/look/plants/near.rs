//! The plants that are there as meshes: those around the camera.

use super::{Branches, Garden, Nursery, ROCK};
use crate::{
    camera::MainCamera,
    look::{ground::SLAB, sky::ONLY_SHADOWS, surroundings::WITH_BRANCHES},
};
use bevy::{camera::visibility::RenderLayers, light::NotShadowCaster, mesh::MeshTag, prelude::*};

/// From here on they have half their sprays, each larger, as their shadows always have; a third
/// further where trees have their branches further.
const LIGHT: f32 = 24.0;

/// Puts the near ones there as we come, and takes them away behind us.
pub fn come_near(
    mut commands: Commands,
    camera: Single<&Transform, With<MainCamera>>,
    (nursery, further): (Res<Nursery>, Res<Branches>),
    mut garden: ResMut<Garden>,
) {
    let further = further.0;
    let light_from = LIGHT * further.clamp(0.7, 1.33);
    let eye = camera.translation;
    let here = (-eye.z / SLAB).floor() as i32;
    let Garden { slabs, near, .. } = &mut *garden;
    near.retain(|&(slab, i), (entity, light)| {
        let plant = slabs.get(&slab).map(|(plants, _)| &plants[i]);
        let away = plant.map_or(f32::MAX, |p| p.at.translation.distance(eye));
        let stays = plant.is_some_and(|plant| away < plant.reach(further) + 5.0);
        if !stays {
            commands.entity(*entity).despawn();
            return false;
        }
        // Not to and fro where somebody waits just there.
        let now = away > light_from + if *light { -1.0 } else { 1.0 };
        if let Some(plant) = plant.filter(|plant| plant.species < ROCK && now != *light) {
            *light = now;
            let mesh = nursery.species[plant.species].seen(now);
            commands.entity(*entity).insert(Mesh3d(mesh));
        }
        true
    });
    for slab in here - 2..=here + 2 {
        let Some((plants, _)) = slabs.get(&slab) else {
            continue;
        };
        for (i, plant) in plants.iter().enumerate() {
            // A little before the first of it is seen.
            if plant.at.translation.distance_squared(eye) > (plant.reach(further) + 3.0).powi(2)
                || near.contains_key(&(slab, i))
            {
                continue;
            }
            let light = plant.at.translation.distance(eye) > light_from;
            let entity = if plant.species >= ROCK {
                commands
                    .spawn((
                        Mesh3d(nursery.rocks[plant.species - ROCK].clone()),
                        MeshMaterial3d(nursery.rock.clone()),
                        plant.at,
                    ))
                    .id()
            } else {
                let kind = &nursery.species[plant.species];
                commands
                    .spawn((
                        Mesh3d(kind.seen(light)),
                        MeshMaterial3d(kind.near.clone()),
                        MeshTag::new(plant.tag),
                        plant.at,
                        NotShadowCaster,
                        RenderLayers::layer(WITH_BRANCHES),
                        children![(
                            Mesh3d(kind.shadow.clone()),
                            MeshMaterial3d(kind.near.clone()),
                            RenderLayers::layer(ONLY_SHADOWS),
                        )],
                    ))
                    .id()
            };
            near.insert((slab, i), (entity, light));
        }
    }
}
