//! The grass near us, blade by blade, out to where the photographed tufts of `plants/mow.rs` take over.
//!
//! Small square tiles lie round the eye, all of them with the same few meshes. Which blade stands
//! where, how tall, how dry and in what light, `blades.wesl` works out from the soil (`soil.rs`) under
//! it. With distance there are fewer and wider blades, one at a time, so nobody sees a step.

mod soil;
mod tile;

use self::{
    soil::Soil,
    tile::{LEVELS, tile},
};
use super::{
    NOT_MIRRORED,
    ground::Built,
    leaves_out,
    lie::Lie,
    weather::{Lit, Live},
};
use crate::{
    camera::MainCamera,
    quality::Quality,
    world::{TheRoad, on_the_long_road},
};
use bevy::{
    asset::embedded_asset,
    camera::{
        primitives::Aabb,
        visibility::{NoAutoAabb, RenderLayers},
    },
    light::NotShadowCaster,
    mesh::MeshVertexBufferLayoutRef,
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

/// Metres along a tile's side. blades.wesl has it too.
const TILE: f32 = 2.0;
/// No blades further off than this; it has to fit into the soil's square.
const REACH: f32 = 30.0;
const _: () = assert!(REACH + 1.0 <= soil::WIDE * 0.5);
/// Blades in a tile right at our feet, times `Has::blades`.
const BLADES: f32 = 1150.0;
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
                    (till, lay)
                        .chain()
                        .run_if(|lawn: Res<Lawn>| lawn.grows())
                        .run_if(on_the_long_road),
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

#[derive(Component)]
struct Tile;

/// What stays the same of a tile, wherever it's laid.
fn always(material: &Handle<Lit<Blades>>) -> impl Bundle {
    (
        Tile,
        MeshMaterial3d(material.clone()),
        (NoAutoAabb, NotShadowCaster),
        RenderLayers::layer(NOT_MIRRORED),
    )
}

/// Which of `LEVELS` a tile has, seen from there; none if it's too far off.
fn level(cell: IVec2, eye: Vec2) -> Option<usize> {
    let low = cell.as_vec2() * TILE;
    // The eye can go a step before they're laid again.
    let away = (eye.clamp(low, low + TILE).distance(eye) - 1.0).max(0.0);
    (away < REACH).then(|| LEVELS.iter().rposition(|one| away >= one.from).unwrap())
}

/// The room a tile's blades take, on ground that rises by so much.
fn around(rises: f32) -> Aabb {
    Aabb::from_min_max(
        Vec3::new(-0.8, -0.1, -0.8),
        Vec3::new(TILE + 0.8, rises + 1.3, TILE + 0.8),
    )
}

/// Lays the tiles round the eye, each with the mesh for its distance. Those left behind are laid anew in
/// front: to make some thirty and take as many away, metre after metre, costs the processor more.
fn lay(
    mut commands: Commands,
    camera: Single<&Transform, (With<MainCamera>, Without<Tile>)>,
    mut lawn: ResMut<Lawn>,
    mut laid_ones: Query<(&mut Transform, &mut Aabb, &mut Mesh3d), With<Tile>>,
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
    let level = |cell| level(cell, eye.xz());
    let gone = tiles.extract_if(|&cell, _| level(cell).is_none());
    let mut behind: Vec<Entity> = gone.map(|(_, (entity, _))| entity).collect();
    let middle = (eye.xz() / TILE).floor().as_ivec2();
    let wide = (REACH / TILE) as i32 + 1;
    for cell in (-wide..=wide).flat_map(|i| (-wide..=wide).map(move |j| middle + IVec2::new(i, j)))
    {
        let Some(level) = level(cell) else { continue };
        if let Some((entity, was)) = tiles.get_mut(&cell) {
            if *was != level {
                *was = level;
                if let Ok((.., mut mesh)) = laid_ones.get_mut(*entity) {
                    mesh.0 = meshes[level].clone();
                }
            }
            continue;
        }
        let corner = cell.as_vec2() * TILE;
        let Some((low, high)) = soil.grows(corner, TILE) else {
            continue;
        };
        let around = around(high - low);
        let place = Transform::from_xyz(corner.x, low, corner.y);
        if let Some(entity) = behind.pop()
            && let Ok((mut at, mut room, mut mesh)) = laid_ones.get_mut(entity)
        {
            (*at, *room) = (place, around);
            mesh.set_if_neq(Mesh3d(meshes[level].clone()));
            tiles.insert(cell, (entity, level));
            continue;
        }
        let mesh = Mesh3d(meshes[level].clone());
        let tile = commands.spawn((place, around, mesh, always(material)));
        tiles.insert(cell, (tile.id(), level));
    }
    for entity in behind {
        commands.entity(entity).despawn();
    }
}

#[cfg(test)]
mod tests {
    use super::tile::{LEVELS, Level};

    #[test]
    fn a_tile_further_off_has_all_the_blades_that_still_stand_there() {
        for Level { from, share, .. } in LEVELS {
            // `standing` in blades.wesl.
            let standing = (4.0 / from.max(4.0)).powf(1.2);
            assert!(share >= standing - 0.01, "{share} of them from {from} m");
        }
    }
}
