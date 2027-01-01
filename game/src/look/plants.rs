//! Trees, bushes, rocks and grass. Within `NEAR` metres they're meshes that sway and cast shadows;
//! further off, one picture each (`far.wesl`), all of a slab's in one mesh. The pictures are of the
//! same meshes, lit the same way (`crown.wesl`), and one dissolves into the other.
//!
//! `tools/plant.py` makes both from scanned trees.

mod grow;
mod leaves;
mod mow;

pub use leaves::unit;
pub use mow::meadow;

use self::leaves::{Model, boulder, plant_mesh};
use super::{
    blades::many,
    ground::{Built, GroundMaterial, SLAB, Skins},
    photo,
    sky::ONLY_SHADOWS,
    weather::{Lit, Live},
};
use crate::{beside::asset, camera::MainCamera, quality::Quality};
use bevy::platform::collections::HashMap;
use bevy::{
    asset::embedded_asset,
    camera::visibility::RenderLayers,
    light::NotShadowCaster,
    mesh::{MeshTag, MeshVertexBufferLayoutRef},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
    },
    shader::{ShaderRef, load_shader_library},
};

pub struct PlantsPlugin;

impl Plugin for PlantsPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "plants.wesl");
        embedded_asset!(app, "plants_shadow.wesl");
        embedded_asset!(app, "far.wesl");
        load_shader_library!(app, "crown.wesl");
        app.add_plugins((
            MaterialPlugin::<Lit<Leaves>>::default(),
            MaterialPlugin::<Lit<Far>>::default(),
        ))
        .init_resource::<Garden>()
        .init_resource::<Branches>()
        .add_systems(Startup, load.after(super::ground::load))
        .add_systems(
            Update,
            (
                further.run_if(resource_changed::<Quality>),
                grow::grow,
                come_near,
                mow::mow.run_if(mow::wanted),
            )
                .chain()
                .after(Built),
        );
    }
}

/// See crown.wesl.
#[derive(ShaderType, Clone, Default)]
struct Form {
    leaf: Vec4,
    crown: Vec4,
    far: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct Leaves {
    #[texture(0)]
    #[sampler(1)]
    photo: Handle<Image>,
    #[uniform(2)]
    form: Form,
    /// Which way each leaf looks, and how much light comes through it. Grass has none.
    #[texture(3)]
    relief: Option<Handle<Image>>,
    /// What's laid over its wood: a linear quarter leaves that as it is.
    #[texture(4)]
    #[sampler(5)]
    bark: Option<Handle<Image>>,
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
    form: Form,
    /// How far each point of it is towards us, how open to the sky, and whether it's wood.
    #[texture(3)]
    deep: Handle<Image>,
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
    shadow: Handle<Mesh>,
    near: Handle<Lit<Leaves>>,
    far: Handle<Lit<Far>>,
    /// Half its width or height, whichever is more.
    half: f32,
    /// Times this it's the size `Prop::scale` means by 1.
    size: f32,
    reach: f32,
}

const PINE: usize = 0;
const OAK: usize = 3;
const BUSH: usize = 5;
const ROCK: usize = 7;
/// Trees are meshes up to here; it has to be within the shadow map.
const NEAR: f32 = 50.0;

/// How much further than `Plant::reach` plants have all their branches.
#[derive(Resource, Default)]
pub struct Branches(pub f32);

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

impl Plant {
    /// How far off it's there as a mesh. Rocks have no far picture, so for them it's always the same.
    fn reach(&self, further: f32) -> f32 {
        if self.species < ROCK {
            self.reach * further
        } else {
            self.reach
        }
    }
}

#[derive(Resource, Default)]
struct Garden {
    slabs: HashMap<i32, (Vec<Plant>, Vec<Entity>)>,
    near: HashMap<(i32, usize), Entity>,
    /// `Has::grass` as it was sown.
    sown: f32,
    /// Grass, by stretch of road.
    mown: HashMap<i32, Vec<Entity>>,
}

macro_rules! plant {
    ($name:literal, $relief:literal) => {
        (
            asset!(concat!("plants/", $name, ".webp")),
            asset!(concat!("plants/", $name, ".bin")),
            asset!(concat!("plants/", $name, "-far.webp")),
            asset!(concat!("plants/", $name, "-deep.webp")),
            asset!(concat!("plants/", $relief, "-n.webp")),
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
        (plant!("pine", "pine"), 0.85, NEAR, 0.30),
        (plant!("fir", "fir"), 1.9, NEAR, 0.35),
        (plant!("fir2", "fir"), 1.55, NEAR, 0.35),
        (plant!("birch2", "birch"), 1.25, NEAR, 0.42),
        (plant!("birch", "birch"), 1.35, NEAR, 0.42),
        (plant!("shrub", "shrub"), 0.75, 42.0, 0.60),
        (plant!("scrub", "scrub"), 1.9, 42.0, 0.45),
    ];
    let barks = [
        asset!("plants/conifer-bark.webp"),
        asset!("plants/birch-bark.webp"),
    ]
    .map(|webp| images.add(photo::repeating(webp)));
    let species = kinds
        .into_iter()
        .enumerate()
        .map(
            |(i, ((webp, bin, far, deep, relief), size, reach, through))| {
                let (image, pixels) = photo::atlas(webp, photo::Tiles::leaves(2, 2, 0.42));
                let photo = images.add(image);
                let Model {
                    mesh,
                    shadow,
                    shape,
                } = plant_mesh(bin, i < BUSH);
                let (image, far_pixels) = photo::atlas(far, photo::Tiles::leaves(4, 4, 0.5));
                let kind = if i < BUSH { 0.0 } else { 0.25 };
                let form = Form {
                    leaf: Vec4::new(through, pixels.x, pixels.y, kind),
                    crown: shape.crown.extend(shape.tall),
                    far: Vec4::new(shape.wide, reach, far_pixels.x, far_pixels.y),
                };
                Species {
                    mesh: meshes.add(mesh),
                    shadow: meshes.add(shadow),
                    near: leaves.add(live.lit(Leaves {
                        photo,
                        form: form.clone(),
                        relief: Some(images.add(photo::numbers(relief, photo::Tiles::plain(2, 2)))),
                        bark: Some(barks[usize::from((OAK..BUSH).contains(&i))].clone()),
                    })),
                    far: fars.add(live.lit(Far {
                        photo: images.add(image),
                        deep: images.add(photo::numbers(deep, photo::Tiles::plain(4, 4))),
                        form,
                    })),
                    half: shape.wide.max(shape.tall * 0.5),
                    size,
                    reach,
                }
            },
        )
        .collect();
    commands.insert_resource(Nursery {
        species,
        rocks: (0..3).map(|i| meshes.add(boulder(i))).collect(),
        rock: skins.land.clone(),
        grass: leaves.add(live.lit(grass(&mut images))),
    });
}

fn grass(images: &mut Assets<Image>) -> Leaves {
    let (image, pixels) = photo::atlas(asset!("plants/grass.webp"), photo::Tiles::plain(4, 1));
    Leaves {
        photo: images.add(image),
        form: Form {
            leaf: Vec4::new(0.62, pixels.x, pixels.y, 1.0),
            ..default()
        },
        relief: None,
        bark: None,
    }
}

/// How far trees have all their branches, and how much grass grows, in this setting.
fn further(
    mut commands: Commands,
    quality: Res<Quality>,
    mut branches: ResMut<Branches>,
    mut garden: ResMut<Garden>,
    (nursery, mut leaves): (Res<Nursery>, ResMut<Assets<Lit<Leaves>>>),
) {
    let has = quality.has();
    if let Some(mut grass) = leaves.get_mut(&nursery.grass) {
        grass.base.form.crown.x = f32::from(u8::from(many(*quality) > 0.0));
    }
    let asked = [("near35", 0.7), ("branches0", 0.02), ("branches2", 2.0)];
    let asked = asked.iter().find(|(word, _)| super::leaves_out(word));
    branches.0 = asked.map_or(has.branches, |&(_, by)| by);
    if garden.sown != has.grass {
        garden.sown = has.grass;
        // It's sown anew.
        for (_, grass) in garden.mown.drain() {
            grass.iter().for_each(|&e| commands.entity(e).despawn());
        }
    }
}

/// Puts the near ones there as we come, and takes them away behind us.
fn come_near(
    mut commands: Commands,
    camera: Single<&Transform, With<MainCamera>>,
    (nursery, further): (Res<Nursery>, Res<Branches>),
    mut garden: ResMut<Garden>,
) {
    let further = further.0;
    let eye = camera.translation;
    let here = (-eye.z / SLAB).floor() as i32;
    let Garden { slabs, near, .. } = &mut *garden;
    near.retain(|&(slab, i), entity| {
        let stays = slabs.get(&slab).is_some_and(|(plants, _)| {
            let plant = &plants[i];
            plant.at.translation.distance_squared(eye) < (plant.reach(further) + 5.0).powi(2)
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
            // A little before the first of it is seen.
            if plant.at.translation.distance_squared(eye) > (plant.reach(further) + 3.0).powi(2)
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
                        NotShadowCaster,
                        children![(
                            Mesh3d(kind.shadow.clone()),
                            MeshMaterial3d(kind.near.clone()),
                            RenderLayers::layer(ONLY_SHADOWS),
                        )],
                    ))
                    .id()
            };
            near.insert((slab, i), entity);
        }
    }
}
