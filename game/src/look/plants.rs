//! Trees, bushes, rocks and grass. Within `NEAR` metres they're meshes that sway and cast shadows;
//! further off, one picture each (`far.wesl`), all of a slab's in one mesh.
//!
//! `tools/plant.py` makes both from scanned trees.

mod grow;
mod leaves;
mod mow;

use self::leaves::{boulder, plant_mesh};
use super::{
    ground::{Built, GroundMaterial, SLAB, Skins},
    photo,
    weather::{Lit, Live},
};
use crate::camera::MainCamera;
use bevy::platform::collections::HashMap;
use bevy::{
    asset::embedded_asset,
    mesh::{MeshTag, MeshVertexBufferLayoutRef},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};

pub struct PlantsPlugin;

impl Plugin for PlantsPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "plants.wesl");
        embedded_asset!(app, "plants_shadow.wesl");
        embedded_asset!(app, "far.wesl");
        app.add_plugins((
            MaterialPlugin::<Lit<Leaves>>::default(),
            MaterialPlugin::<Lit<Far>>::default(),
        ))
        .init_resource::<Garden>()
        .add_systems(Startup, load.after(super::ground::load))
        .add_systems(
            Update,
            (grow::grow, come_near, mow::mow.run_if(mow::wanted))
                .chain()
                .after(Built),
        );
    }
}

/// `leaf`: how much light comes through, the photograph's size in pixels, and 1 for grass.
#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct Leaves {
    #[texture(0)]
    #[sampler(1)]
    photo: Handle<Image>,
    #[uniform(2)]
    leaf: Vec4,
}

impl Material for Leaves {
    fn vertex_shader() -> ShaderRef {
        "embedded://long_detour/look/plants.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://long_detour/look/plants.wesl".into()
    }
    fn prepass_fragment_shader() -> ShaderRef {
        "embedded://long_detour/look/plants_shadow.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::AlphaToCoverage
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

#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct Far {
    #[texture(0)]
    #[sampler(1)]
    photo: Handle<Image>,
    #[uniform(2)]
    leaf: Vec4,
}

impl Material for Far {
    fn vertex_shader() -> ShaderRef {
        "embedded://long_detour/look/far.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://long_detour/look/far.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::AlphaToCoverage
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

/// One scanned plant.
struct Species {
    mesh: Handle<Mesh>,
    near: Handle<Lit<Leaves>>,
    far: Handle<Lit<Far>>,
    /// Half the width of its far picture.
    half: f32,
    /// Times this it's the size `Prop::scale` means by 1.
    size: f32,
    reach: f32,
}

const PINE: usize = 0;
const OAK: usize = 2;
const BUSH: usize = 4;
const ROCK: usize = 6;
/// Trees are meshes up to here; it has to be within the shadow map.
const NEAR: f32 = 50.0;

#[derive(Resource)]
struct Nursery {
    species: Vec<Species>,
    rocks: Vec<Handle<Mesh>>,
    rock: Handle<Lit<GroundMaterial>>,
    grass: Handle<Lit<Leaves>>,
}

struct Plant {
    species: usize,
    at: Transform,
    reach: f32,
    tag: u32,
}

#[derive(Resource, Default)]
struct Garden {
    slabs: HashMap<i32, (Vec<Plant>, Vec<Entity>)>,
    near: HashMap<(i32, usize), Entity>,
    /// Grass, by stretch of road.
    mown: HashMap<i32, Vec<Entity>>,
}

macro_rules! plant {
    ($name:literal) => {
        (
            include_bytes!(concat!("../../assets/plants/", $name, ".webp")).as_slice(),
            include_bytes!(concat!("../../assets/plants/", $name, ".bin")).as_slice(),
        )
    };
}

fn load(
    mut commands: Commands,
    skins: Res<Skins>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut leaves: ResMut<Assets<Lit<Leaves>>>,
    mut fars: ResMut<Assets<Lit<Far>>>,
    live: Res<Live>,
) {
    // Photograph and mesh, size, how far it's a mesh, how much light its leaves let through.
    let kinds = [
        (plant!("pine"), 0.85, NEAR, 0.30),
        (plant!("pine2"), 0.95, NEAR, 0.30),
        (plant!("oak"), 0.58, NEAR, 0.55),
        (plant!("leafy"), 1.95, NEAR, 0.60),
        (plant!("shrub"), 0.75, 42.0, 0.60),
        (plant!("scrub"), 1.9, 42.0, 0.45),
    ];
    let most = if super::leaves_out("near35") {
        35.0
    } else {
        NEAR
    };
    let species = kinds
        .into_iter()
        .enumerate()
        .map(|(i, ((webp, bin), size, reach, through))| {
            let (image, pixels) = photo::atlas(webp);
            let photo = images.add(image);
            let leaf = Vec4::new(
                through,
                pixels.x,
                pixels.y,
                if i < BUSH { 0.0 } else { 0.25 },
            );
            let (mesh, half) = plant_mesh(bin, if through < 0.4 { 1.0 } else { 0.0 });
            Species {
                mesh: meshes.add(mesh),
                near: leaves.add(live.lit(Leaves {
                    photo: photo.clone(),
                    leaf,
                })),
                far: fars.add(live.lit(Far { photo, leaf })),
                half,
                size,
                reach: reach.min(most),
            }
        })
        .collect();
    let (image, pixels) = photo::atlas(include_bytes!("../../assets/plants/grass.webp"));
    commands.insert_resource(Nursery {
        species,
        rocks: (0..3).map(|i| meshes.add(boulder(i))).collect(),
        rock: skins.ground.clone(),
        grass: leaves.add(live.lit(Leaves {
            photo: images.add(image),
            leaf: Vec4::new(0.62, pixels.x, pixels.y, 1.0),
        })),
    });
}

/// Puts the near ones there as we come, and takes them away behind us.
fn come_near(
    mut commands: Commands,
    camera: Single<&Transform, With<MainCamera>>,
    nursery: Res<Nursery>,
    mut garden: ResMut<Garden>,
) {
    let eye = camera.translation;
    let here = (-eye.z / SLAB).floor() as i32;
    let Garden { slabs, near, .. } = &mut *garden;
    near.retain(|&(slab, i), entity| {
        let stays = slabs.get(&slab).is_some_and(|(plants, _)| {
            let plant = &plants[i];
            plant.at.translation.distance_squared(eye) < (plant.reach + 5.0).powi(2)
        });
        if !stays {
            commands.entity(*entity).despawn();
        }
        stays
    });
    for slab in here - 2..=here + 2 {
        let Some((plants, _)) = slabs.get(&slab) else {
            continue;
        };
        for (i, plant) in plants.iter().enumerate() {
            // A little before the picture gives way.
            if plant.at.translation.distance_squared(eye) > (plant.reach + 3.0).powi(2)
                || near.contains_key(&(slab, i))
            {
                continue;
            }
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
                        Mesh3d(kind.mesh.clone()),
                        MeshMaterial3d(kind.near.clone()),
                        MeshTag::new(plant.tag),
                        plant.at,
                    ))
                    .id()
            };
            near.insert((slab, i), entity);
        }
    }
}
