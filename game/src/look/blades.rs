//! The grass near us, blade by blade, out to where the photographed tufts of `plants/mow.rs` take over.
//!
//! Small square tiles lie round the eye, all of them with the same few meshes. Which blade stands
//! where, how tall, how dry and in what light, `blades.wesl` works out from the soil (`soil.rs`) under
//! it. With distance there are fewer and wider blades, one at a time, so nobody sees a step.

mod soil;

use self::soil::Soil;
use super::{
    NOT_MIRRORED,
    ground::Built,
    leaves_out,
    lie::Lie,
    plants::unit,
    weather::{Lit, Live},
};
use crate::{camera::MainCamera, quality::Quality, world::TheRoad};
use bevy::{
    asset::{RenderAssetUsages, embedded_asset},
    camera::{
        primitives::Aabb,
        visibility::{NoAutoAabb, RenderLayers},
    },
    light::NotShadowCaster,
    mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    platform::collections::HashMap,
    prelude::*,
    render::{
        render_resource::{
            AsBindGroup, Buffer, RenderPipelineDescriptor, SpecializedMeshPipelineError,
        },
        renderer::{RenderDevice, RenderQueue},
    },
    shader::ShaderRef,
};
use std::f32::consts::TAU;

/// Metres along a tile's side. blades.wesl has it too.
const TILE: f32 = 2.0;
/// No blades further off than this; it has to fit into the soil's square.
const REACH: f32 = 30.0;
const _: () = assert!(REACH + 1.0 <= soil::WIDE * 0.5);
/// Blades in a tile right at our feet, times `Has::blades`.
const BLADES: f32 = 1150.0;
/// From `from` metres on, a tile has only a `share` of its blades, which has to be at least what
/// `standing` in blades.wesl leaves there. `rows` and `stalk`: how high up a blade or a stalk its
/// corners are, without the tip.
struct Level {
    from: f32,
    share: f32,
    rows: &'static [f32],
    stalk: &'static [f32],
}

const fn level(from: f32, share: f32, rows: &'static [f32], stalk: &'static [f32]) -> Level {
    Level {
        from,
        share,
        rows,
        stalk,
    }
}

const LEVELS: [Level; 6] = [
    level(0.0, 1.0, &[0.0, 0.38, 0.72], &[0.0, 0.5, 0.74, 0.80, 0.91]),
    level(5.0, 0.77, &[0.0, 0.55], &[0.0, 0.5, 0.74, 0.84]),
    level(8.0, 0.44, &[0.0, 0.55], &[0.0, 0.74, 0.84]),
    level(11.5, 0.29, &[0.0, 0.55], &[0.0, 0.74, 0.84]),
    level(15.0, 0.21, &[0.0], &[0.0, 0.74, 0.84]),
    level(21.0, 0.14, &[0.0], &[0.0, 0.74, 0.84]),
];
/// One blade in so many is a stalk with a seed head, where they grow thickest.
const STALKS: u32 = 10;
const TUFTS: f32 = 22.0;

pub struct BladesPlugin;

impl Plugin for BladesPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "blades.wesl");
        app.add_plugins(MaterialPlugin::<Lit<Blades>>::default())
            .add_systems(PreStartup, dig.after(super::weather::prepare))
            .add_systems(
                Update,
                (
                    sow.run_if(resource_changed::<Quality>),
                    (till, lay).chain().run_if(|lawn: Res<Lawn>| lawn.grows()),
                )
                    .chain()
                    .after(Built),
            );
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct Blades {
    #[storage(0, read_only, buffer, visibility(vertex))]
    soil: Buffer,
}

impl Material for Blades {
    fn vertex_shader() -> ShaderRef {
        "embedded://long_detour/look/blades.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://long_detour/look/blades.wesl".into()
    }
    fn enable_shadows() -> bool {
        false
    }
    fn enable_prepass() -> bool {
        false
    }
    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

#[derive(Resource)]
struct Lawn {
    soil: Soil,
    material: Handle<Lit<Blades>>,
    /// One for each of `LEVELS`, or none where the setting has no blades.
    meshes: Vec<Handle<Mesh>>,
    /// What's laid, and with which of the meshes.
    tiles: HashMap<IVec2, (Entity, usize)>,
    /// Where the eye was when they were laid, in metres.
    laid: Option<IVec2>,
}

impl Lawn {
    fn grows(&self) -> bool {
        !self.meshes.is_empty()
    }
}

/// How many blades this setting has, times `BLADES`. For measuring: `?try=noblades`.
pub fn many(quality: Quality) -> f32 {
    if leaves_out("noblades") || leaves_out("nograss") {
        0.0
    } else {
        quality.has().blades
    }
}

fn dig(
    mut commands: Commands,
    device: Res<RenderDevice>,
    live: Res<Live>,
    mut materials: ResMut<Assets<Lit<Blades>>>,
) {
    let soil = Soil::new(&device);
    let material = materials.add(live.lit(Blades {
        soil: soil.buffer.clone(),
    }));
    commands.insert_resource(Lawn {
        soil,
        material,
        meshes: Vec::new(),
        tiles: HashMap::default(),
        laid: None,
    });
}

fn sow(
    mut commands: Commands,
    quality: Res<Quality>,
    mut lawn: ResMut<Lawn>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    for (_, (tile, _)) in lawn.tiles.drain() {
        commands.entity(tile).despawn();
    }
    lawn.laid = None;
    let blades = (BLADES * many(*quality)) as u32;
    lawn.meshes = (0..LEVELS.len())
        .filter(|_| blades > 0)
        .map(|level| meshes.add(tile(blades, level)))
        .collect();
}

fn till(
    camera: Single<&Transform, With<MainCamera>>,
    road: Res<TheRoad>,
    mut lie: ResMut<Lie>,
    mut lawn: ResMut<Lawn>,
    queue: Res<RenderQueue>,
) {
    lawn.soil
        .follow(&road.0, &mut lie, camera.translation.xz(), &queue);
}

/// Lays the tiles round the eye, each with the mesh for its distance.
fn lay(
    mut commands: Commands,
    camera: Single<&Transform, With<MainCamera>>,
    mut lawn: ResMut<Lawn>,
) {
    let eye = camera.translation;
    let here = eye.xz().floor().as_ivec2();
    if lawn.laid == Some(here) {
        return;
    }
    let Lawn {
        soil,
        material,
        meshes,
        tiles,
        laid,
    } = &mut *lawn;
    *laid = Some(here);
    let level = |cell: IVec2| {
        let low = cell.as_vec2() * TILE;
        // The eye can go a step before they're laid again.
        let away = (eye.xz().clamp(low, low + TILE).distance(eye.xz()) - 1.0).max(0.0);
        (away < REACH).then(|| LEVELS.iter().rposition(|one| away >= one.from).unwrap())
    };
    tiles.retain(|&cell, (entity, _)| {
        let stays = level(cell).is_some();
        if !stays {
            commands.entity(*entity).despawn();
        }
        stays
    });
    let middle = (eye.xz() / TILE).floor().as_ivec2();
    let wide = (REACH / TILE) as i32 + 1;
    for cell in (-wide..=wide).flat_map(|i| (-wide..=wide).map(move |j| middle + IVec2::new(i, j)))
    {
        let Some(level) = level(cell) else { continue };
        if let Some((entity, was)) = tiles.get_mut(&cell) {
            if *was != level {
                *was = level;
                commands
                    .entity(*entity)
                    .insert(Mesh3d(meshes[level].clone()));
            }
            continue;
        }
        let corner = cell.as_vec2() * TILE;
        let Some((low, high)) = soil.grows(corner, TILE) else {
            continue;
        };
        let around = Aabb::from_min_max(
            Vec3::new(-0.8, -0.1, -0.8),
            Vec3::new(TILE + 0.8, high - low + 1.3, TILE + 0.8),
        );
        let tile = commands.spawn((
            Mesh3d(meshes[level].clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_xyz(corner.x, low, corner.y),
            (around, NoAutoAabb, NotShadowCaster),
            RenderLayers::layer(NOT_MIRRORED),
        ));
        tiles.insert(cell, (tile.id(), level));
    }
}

/// The blades of a tile for one of `LEVELS`. position: where its tuft is, across and along the tile,
/// and between them its place in the order in which they go. uv: across the blade, -1 to 1, and up it.
/// uv_b: numbers of its own. colour: from the tuft to its foot; 1 for a stalk; the tuft's own number.
fn tile(blades: u32, level: usize) -> Mesh {
    let mut positions = Vec::new();
    let mut uvs = Vec::new();
    let mut own = Vec::new();
    let mut colours = Vec::new();
    let mut indices = Vec::new();
    let Level {
        share, rows, stalk, ..
    } = LEVELS[level];
    for i in 0..(blades as f32 * share) as u32 {
        let r = |k: u32| unit(i, 70 + k);
        let loose = r(0) < 0.3;
        let tuft = if loose {
            1000 + i
        } else {
            (r(1) * TUFTS) as u32
        };
        let (sin, cos) = (r(2) * TAU).sin_cos();
        let out = if loose {
            0.01
        } else {
            0.16 * r(3).powf(0.7) * (0.6 + 0.8 * unit(tuft, 63))
        };
        let heads = i % STALKS == 5;
        let rows = if heads { stalk } else { rows };
        let first = positions.len() as u32;
        let mut corner = |side: f32, up: f32| {
            positions.push([unit(tuft, 61), i as f32 / blades as f32, unit(tuft, 62)]);
            uvs.push([side, up]);
            own.push([r(4), r(5)]);
            colours.push([
                cos * out,
                sin * out,
                f32::from(u8::from(heads)),
                unit(tuft, 64),
            ]);
        };
        for &up in rows {
            corner(-1.0, up);
            corner(1.0, up);
        }
        corner(0.0, 1.0);
        let pairs = rows.len() as u32;
        for row in 0..pairs - 1 {
            indices.extend([0, 1, 2, 2, 1, 3].map(|c| first + row * 2 + c));
        }
        indices.extend([0, 1, 2].map(|c| first + (pairs - 1) * 2 + c));
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, own)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
    .with_inserted_indices(Indices::U32(indices))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tile_further_off_has_all_the_blades_that_still_stand_there() {
        for Level { from, share, .. } in LEVELS {
            // `standing` in blades.wesl.
            let standing = (4.0 / from.max(4.0)).powf(1.2);
            assert!(share >= standing - 0.01, "{share} of them from {from} m");
        }
    }
}
