//! The plants that are there as meshes: those around the camera.

use super::{BUSH, Branches, Garden, Nursery, Plant, ROCK, YOUNG};
use crate::{
    camera::MainCamera,
    look::{ground::SLAB, mirror::MIRRORED_TREES, sky::ONLY_SHADOWS, surroundings::WITH_BRANCHES},
};
use bevy::{camera::visibility::RenderLayers, light::NotShadowCaster, mesh::MeshTag, prelude::*};

/// From the first on they have half their sprays, each larger, as their shadows always have. From the
/// second on it's a quarter, and no twigs, and their shadows have no more. Both are a third further
/// where trees have their branches further.
const LIGHTER: [f32; 2] = [24.0, 36.0];

/// How much simpler this species gets at most. Each model in view is one more thing to draw, in every
/// shadow map too. A bush soon has its far picture, and a young fir has few triangles to begin with.
fn simplest(species: usize) -> usize {
    if species < BUSH && species != YOUNG {
        2
    } else {
        1
    }
}

/// One that's there as a mesh.
pub struct Near {
    entity: Entity,
    /// What casts its shadow. A rock does that itself.
    shade: Option<Entity>,
    /// 0 with all its sprays, up to 2.
    level: usize,
}

/// Puts the near ones there as we come, and takes them away behind us.
pub fn come_near(
    mut commands: Commands,
    camera: Single<&Transform, With<MainCamera>>,
    (nursery, further): (Res<Nursery>, Res<Branches>),
    mut garden: ResMut<Garden>,
) {
    let lighter = LIGHTER.map(|from| from * further.0.clamp(0.7, 1.33));
    let eye = camera.translation;
    let here = (-eye.z / SLAB).floor() as i32;
    let Garden { slabs, near, .. } = &mut *garden;
    near.retain(|&(slab, i), one| {
        let plant = slabs.get(&slab).map(|(plants, _)| &plants[i]);
        let away = plant.map_or(f32::MAX, |p| p.at.translation.distance(eye));
        let Some(plant) = plant.filter(|plant| away < plant.reach(further.0) + 5.0) else {
            commands.entity(one.entity).despawn();
            return false;
        };
        // Not to and fro where somebody waits just there.
        let edge = |i| if one.level > i { -1.0 } else { 1.0 };
        let level = (0..simplest(plant.species))
            .filter(|&i| away > lighter[i] + edge(i))
            .count();
        if plant.species < ROCK && level != one.level {
            one.level = level;
            let kind = &nursery.species[plant.species];
            commands.entity(one.entity).insert(Mesh3d(kind.seen(level)));
            if let Some(shade) = one.shade {
                let mesh = kind.seen(level.max(1));
                commands.entity(shade).insert(Mesh3d(mesh));
            }
        }
        true
    });
    for slab in here - 2..=here + 2 {
        let Some((plants, _)) = slabs.get(&slab) else {
            continue;
        };
        for (i, plant) in plants.iter().enumerate() {
            let away = plant.at.translation.distance(eye);
            // A little before the first of it is seen.
            if away < plant.reach(further.0) + 3.0 && !near.contains_key(&(slab, i)) {
                let level = lighter.iter().filter(|&&from| away > from).count();
                let level = level.min(simplest(plant.species));
                near.insert((slab, i), put(plant, level, &nursery, &mut commands));
            }
        }
    }
}

fn put(plant: &Plant, level: usize, nursery: &Nursery, commands: &mut Commands) -> Near {
    if plant.species >= ROCK {
        let rock = commands.spawn((
            Mesh3d(nursery.rocks[plant.species - ROCK].clone()),
            MeshMaterial3d(nursery.rock.clone()),
            plant.at,
        ));
        return Near {
            entity: rock.id(),
            shade: None,
            level,
        };
    }
    let kind = &nursery.species[plant.species];
    let shade = commands.spawn((
        Mesh3d(kind.seen(level.max(1))),
        MeshMaterial3d(kind.near.clone()),
        RenderLayers::layer(ONLY_SHADOWS),
    ));
    let shade = shade.id();
    // The mirror is drawn at a third of the width, where a tree at your side is as small as one far off.
    let mirrored = commands.spawn((
        Mesh3d(kind.seen(simplest(plant.species))),
        MeshMaterial3d(kind.near.clone()),
        MeshTag::new(plant.tag),
        NotShadowCaster,
        RenderLayers::layer(MIRRORED_TREES),
    ));
    let mirrored = mirrored.id();
    let mut tree = commands.spawn((
        Mesh3d(kind.seen(level)),
        MeshMaterial3d(kind.near.clone()),
        MeshTag::new(plant.tag),
        plant.at,
        NotShadowCaster,
        RenderLayers::layer(WITH_BRANCHES),
    ));
    Near {
        entity: tree.add_children(&[shade, mirrored]).id(),
        shade: Some(shade),
        level,
    }
}
