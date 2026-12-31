//! Trees, bushes, rocks and grass. Within `NEAR` metres they're meshes that sway and cast shadows;
//! further off, one picture each (`far.wesl`), all of a slab's in one mesh.
//!
//! `tools/plant.py` makes both from scanned trees.

use super::{
    ground::{Built, GroundMaterial, Lie, SLAB, Skins, Slabs, reaches},
    photo,
    weather::{Lit, Live},
};
use crate::{camera::MainCamera, world::TheRoad};
use bevy::platform::collections::{HashMap, HashSet};
use bevy::{
    asset::{RenderAssetUsages, embedded_asset},
    camera::primitives::Aabb,
    light::NotShadowCaster,
    mesh::{Indices, MeshTag, MeshVertexBufferLayoutRef, PrimitiveTopology},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};
use road::Kind;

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
        .add_systems(Update, (grow, come_near, mow).chain().after(Built));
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
        "embedded://long_road/look/plants.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://long_road/look/plants.wesl".into()
    }
    fn prepass_fragment_shader() -> ShaderRef {
        "embedded://long_road/look/plants_shadow.wesl".into()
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
        "embedded://long_road/look/far.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://long_road/look/far.wesl".into()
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

struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn floats<const N: usize>(&mut self) -> [f32; N] {
        std::array::from_fn(|_| f32::from_le_bytes(self.take()))
    }
    fn take<const N: usize>(&mut self) -> [u8; N] {
        let (a, b) = self.0.split_at(N);
        self.0 = b;
        a.try_into().unwrap()
    }
}

/// Leaves and wood in one mesh; wood has no place in the photograph, so its uv is below 0.
/// `fuller` tilts and widens the cards with leaves, so that none is seen only by its edge.
fn plant_mesh(bin: &[u8], fuller: f32) -> (Mesh, f32) {
    let mut r = Reader(bin);
    let [_, half, ..] = r.floats::<7>();
    let (mut positions, mut normals, mut uvs, mut sways, mut colours, mut indices) =
        (vec![], vec![], vec![], vec![], vec![], vec![]);
    for wood in [false, true] {
        let first = positions.len() as u32;
        let (vertices, count) = (u32::from_le_bytes(r.take()), u32::from_le_bytes(r.take()));
        for _ in 0..vertices {
            let [x, y, z, nx, ny, nz, a, b, c, sway] = r.floats();
            positions.push([x, y, z]);
            normals.push([nx, ny, nz]);
            sways.push([sway, 1.0]);
            if wood {
                uvs.push([-1.0, -1.0]);
                colours.push([a, b, c, 0.75]);
            } else {
                uvs.push([a, b]);
                colours.push([1.0, 1.0, 1.0, c]);
            }
        }
        if !wood && fuller > 0.0 {
            for (i, card) in positions.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                let corners: [Vec3; 4] = std::array::from_fn(|k| Vec3::from(card[k]));
                let middle = (corners[0] + corners[1] + corners[2] + corners[3]) * 0.25;
                let flat = (corners[1] - corners[0]).cross(corners[2] - corners[0]);
                // One that lies flat rolls about its branch, one that stands turns about the trunk.
                let axis = if flat.y.abs() > 0.7 * flat.length() {
                    middle.with_y(0.0).normalize_or(Vec3::X)
                } else {
                    Vec3::Y
                };
                let turn = (unit(i as u32, 7) - 0.5) * 2.4 * fuller;
                let turn = Quat::from_axis_angle(axis, turn + 0.3 * turn.signum());
                for (to, from) in card.iter_mut().zip(corners) {
                    *to = (middle + turn * (from - middle) * (1.0 + 0.3 * fuller)).to_array();
                }
            }
        }
        for _ in 0..count {
            indices.push(first + u16::from_le_bytes(r.take()) as u32);
        }
    }
    (mesh(positions, normals, uvs, sways, colours, indices), half)
}

fn mesh(
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    more: Vec<[f32; 2]>,
    colours: Vec<[f32; 4]>,
    indices: Vec<u32>,
) -> Mesh {
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, more)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
    .with_inserted_indices(Indices::U32(indices))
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
        .map(|((webp, bin), size, reach, through)| {
            let (image, pixels) = photo::atlas(webp);
            let photo = images.add(image);
            let leaf = Vec4::new(through, pixels.x, pixels.y, 0.0);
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

/// A worn boulder, about a metre across: a ball cut by a few planes.
fn boulder(seed: u32) -> Mesh {
    let mut mesh = Sphere::new(1.0).mesh().ico(4).unwrap();
    let cuts: Vec<(Vec3, f32)> = (0..11)
        .map(|i| {
            let r = |k| unit(seed * 31 + i, k);
            let d = Vec3::new(r(1) - 0.5, r(2) - 0.4, r(3) - 0.5).normalize();
            (d, 0.52 + 0.3 * r(4))
        })
        .collect();
    let mut count = 0;
    if let Some(bevy::mesh::VertexAttributeValues::Float32x3(points)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
    {
        for p in points.iter_mut() {
            let mut v = Vec3::from(*p);
            for &(d, r) in &cuts {
                let over = v.dot(d) - r;
                if over > 0.0 {
                    v -= d * over * 0.93;
                }
            }
            let bump = (v.x * 9.0 + seed as f32).sin() * (v.y * 11.0).sin() * (v.z * 8.0).cos();
            *p = (v * (1.0 + 0.03 * bump) * Vec3::new(0.8, 0.62, 0.7)).to_array();
        }
        count = points.len();
    }
    mesh.compute_normals();
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, vec![[99.0f32, 0.0]; count]);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1.0f32, 1.0, 0.0, 1.0]; count]);
    mesh
}

/// 0 to 1, always the same for the same numbers.
fn unit(a: u32, b: u32) -> f32 {
    let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    ((h ^ (h >> 15)) >> 8) as f32 / 16_777_216.0
}

/// The far pictures of each new slab, and what stands in it.
fn grow(
    mut commands: Commands,
    slabs: Res<Slabs>,
    nursery: Res<Nursery>,
    road: Res<TheRoad>,
    mut lie: ResMut<Lie>,
    mut garden: ResMut<Garden>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let garden = &mut *garden;
    garden.slabs.retain(|index, (_, entities)| {
        let stays = slabs.built.contains_key(index);
        if !stays {
            entities.iter().for_each(|&e| commands.entity(e).despawn());
        }
        stays
    });
    let new: Vec<i32> = slabs
        .built
        .keys()
        .copied()
        .filter(|index| !garden.slabs.contains_key(index))
        .collect();
    for index in new {
        let (z0, z1) = (-index as f32 * SLAB, -(index + 1) as f32 * SLAB);
        let middle = Vec3::new(0.0, 0.0, (z0 + z1) * 0.5);
        let mut plants = Vec::new();
        let mut sheets: Vec<(Vec<_>, Vec<_>, Vec<_>, Vec<_>, Vec<_>, Vec<u32>)> =
            nursery.species.iter().map(|_| default()).collect();
        let miles = [road.0.index_of(z0 - 0.01), road.0.index_of(z1 + 0.01)];
        for mile in miles[0]..=miles[1] {
            let placed = road.0.placed(mile);
            for (i, prop) in placed.props().iter().enumerate() {
                let p = prop.pos + placed.origin;
                if p.z > z0 || p.z <= z1 {
                    continue;
                }
                let other = unit(i as u32, 77);
                let species = match prop.kind {
                    Kind::Pine => PINE + (prop.variety > 0.5) as usize,
                    Kind::Broadleaf => OAK + (prop.variety > 0.6) as usize,
                    Kind::Bush => BUSH + (prop.variety > 0.5) as usize,
                    Kind::Rock => ROCK,
                    _ => continue,
                };
                let sun = lie.sun(&road.0, p.x, p.z);
                if species == ROCK {
                    plants.push(Plant {
                        species: ROCK + (other * 3.0) as usize,
                        at: Transform::from_translation(p - Vec3::Y * 0.12 * prop.scale)
                            .with_rotation(Quat::from_rotation_y(prop.yaw))
                            .with_scale(Vec3::splat(prop.scale * 1.25)),
                        reach: 160.0,
                        tag: 255,
                    });
                    continue;
                }
                let kind = &nursery.species[species];
                let scale = prop.scale * kind.size;
                let tint = 0.8 + 0.4 * other;
                plants.push(Plant {
                    species,
                    at: Transform::from_translation(p - Vec3::Y * 0.05)
                        .with_rotation(Quat::from_rotation_y(prop.yaw))
                        .with_scale(Vec3::splat(scale)),
                    reach: kind.reach,
                    tag: (sun * 255.0) as u32 | (((tint * 100.0) as u32) << 8),
                });
                // What reaches its foot and its top past the other trees.
                let half = kind.half * scale;
                let foot = sun * lie.woods(p.x, p.y + half * 0.3, p.z, half + 2.0);
                let top = sun * lie.woods(p.x, p.y + half * 1.7, p.z, half + 2.0);
                let sheet = &mut sheets[species];
                let first = sheet.0.len() as u32;
                let local = p - middle;
                let warm = 0.94 + 0.12 * unit(i as u32, 5);
                for uv in [[0.0f32, 1.0f32], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]] {
                    sheet.0.push(local.to_array());
                    sheet
                        .1
                        .push([half, prop.yaw / std::f32::consts::TAU, kind.reach]);
                    sheet.2.push(uv);
                    sheet.3.push([foot, top]);
                    sheet.4.push([tint * warm, tint, tint / warm, 1.0]);
                }
                sheet
                    .5
                    .extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
            }
        }
        let entities = sheets
            .into_iter()
            .zip(&nursery.species)
            .filter(|(sheet, _)| !sheet.0.is_empty())
            .map(|((a, b, c, d, e, f), kind)| {
                // The quads grow in the shader, so their box here is bigger than their points.
                let (mut low, mut high) = (Vec3::MAX, Vec3::MIN);
                for &p in &a {
                    low = low.min(Vec3::from(p));
                    high = high.max(Vec3::from(p));
                }
                let more = Vec3::new(14.0, 1.0, 14.0);
                commands
                    .spawn((
                        Mesh3d(meshes.add(mesh(a, b, c, d, e, f))),
                        MeshMaterial3d(kind.far.clone()),
                        Transform::from_translation(middle),
                        Aabb::from_min_max(low - more, high + more + Vec3::Y * 30.0),
                        NotShadowCaster,
                    ))
                    .id()
            })
            .collect();
        garden.slabs.insert(index, (plants, entities));
    }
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

/// Grass along the road, in stretches of this many metres.
const STRETCH: f32 = 16.0;
const GRASS_AHEAD: i32 = 7;
/// Metres to the side where grass can begin, and how far it goes from there.
const GRAVEL: f32 = 4.7;
const REACH: f32 = 24.0;
/// The net under a stretch.
const ROWS: usize = 8;
const COLUMNS: usize = 9;

fn mow(
    mut commands: Commands,
    camera: Single<&Transform, With<MainCamera>>,
    nursery: Res<Nursery>,
    road: Res<TheRoad>,
    mut lie: ResMut<Lie>,
    mut garden: ResMut<Garden>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut bare: Local<Option<bool>>,
) {
    if *bare.get_or_insert_with(|| super::leaves_out("nograss")) {
        return;
    }
    let here = (reaches(&road.0, camera.translation.z) / STRETCH).floor() as i32;
    let first = garden.mown.is_empty();
    garden.mown.retain(|&i, entities| {
        let stays = i >= here - 3 && i <= here + GRASS_AHEAD + 1;
        if !stays {
            entities.iter().for_each(|&e| commands.entity(e).despawn());
        }
        stays
    });
    let mut done = HashSet::new();
    for stretch in here - 2..=here + GRASS_AHEAD {
        if garden.mown.contains_key(&stretch) || (!first && !done.is_empty()) {
            continue;
        }
        done.insert(stretch);
        let middle = road.0.at((stretch as f32 + 0.5) * STRETCH).pos;
        let entities = [-1.0f32, 1.0]
            .into_iter()
            .map(|side| {
                let (mut a, mut b, mut c, mut d, mut e, mut f) =
                    (vec![], vec![], vec![], vec![], vec![], vec![]);
                // The ground on a coarse net, and each tuft between its knots.
                let net: Vec<[(Vec3, bool); COLUMNS]> = (0..=ROWS)
                    .map(|row| {
                        let s = (stretch as f32 + row as f32 / ROWS as f32) * STRETCH;
                        let frame = road.0.at(s);
                        let flat = Vec3::new(frame.right.x, 0.0, frame.right.z).normalize();
                        std::array::from_fn(|column| {
                            let out = (column as f32 / (COLUMNS - 1) as f32).powf(1.5) * REACH;
                            let p = frame.pos + flat * side * (GRAVEL + out);
                            let g = road.0.ground(p.x, p.z);
                            let grows = g.surface == road::Surface::Grass
                                || (column == 0 && g.lateral.abs() < GRAVEL + 0.2);
                            (p.with_y(g.height), grows && g.normal.y > 0.75)
                        })
                    })
                    .collect();
                let sun = lie.sun(&road.0, middle.x + side * 9.0, middle.z);
                for i in 0..1500u32 {
                    let r = |k| {
                        unit(
                            (stretch * 2 + (side > 0.0) as i32) as u32 ^ 0x5bd1,
                            i * 8 + k,
                        )
                    };
                    // Thickest just past the gravel.
                    let out = r(0).powf(1.9);
                    let lateral = GRAVEL + out * REACH;
                    let across = out.powf(1.0 / 1.5) * (COLUMNS - 1) as f32;
                    let along = r(1) * ROWS as f32;
                    let (row, column) = (
                        (along as usize).min(ROWS - 1),
                        (across as usize).min(COLUMNS - 2),
                    );
                    let (u, v) = (across - column as f32, along - row as f32);
                    let knots = [
                        net[row][column],
                        net[row][column + 1],
                        net[row + 1][column],
                        net[row + 1][column + 1],
                    ];
                    if knots.iter().any(|knot| !knot.1) {
                        continue;
                    }
                    let p = knots[0]
                        .0
                        .lerp(knots[1].0, u)
                        .lerp(knots[2].0.lerp(knots[3].0, u), v);
                    // Patches where it's thin, and a ragged start.
                    let patch = 0.5
                        + 0.5 * (p.x * 0.19 + (p.z * 0.13).sin() * 2.0).sin() * (p.z * 0.17).cos();
                    let sparse = 4.9 + 2.6 * r(2) * r(2) + 0.9 * patch;
                    if r(3) < 0.35 * patch {
                        continue;
                    }
                    if lateral < sparse {
                        continue;
                    }
                    let p = p - Vec3::Y * 0.04;
                    // Low at the gravel, taller away from it.
                    let rise = ((lateral - 4.6) / 4.5).clamp(0.0, 1.0);
                    let size = (0.45 + 0.75 * r(5)) * (0.42 + 0.68 * rise) * (1.1 - 0.35 * patch);
                    let yaw = r(4) * std::f32::consts::PI;
                    let (sin, cos) = yaw.sin_cos();
                    let wide = Vec3::new(cos, 0.0, sin) * 0.60 * size;
                    let lean = Vec3::new(r(5) - 0.5, 0.0, r(6) - 0.5) * 0.22 * size;
                    let up = Vec3::Y * 0.72 * size + lean;
                    let cell = (r(7) * 4.0).floor().min(3.0);
                    let green = (unit(i, stretch as u32 ^ 99) * 0.5 + 0.75 * (1.0 - rise)).min(1.0);
                    let tint = 0.72 + 0.24 * r(6);
                    let first = a.len() as u32;
                    for (u, v) in [(0.0f32, 1.0f32), (1.0, 1.0), (1.0, 0.0), (0.0, 0.0)] {
                        let q = p + wide * (u * 2.0 - 1.0) + up * (1.0 - v) - middle;
                        a.push(q.to_array());
                        b.push([unit(i, 41), 1.0, 0.0]);
                        c.push([(cell + 0.01 + u * 0.98) * 0.25, 0.01 + v * 0.58]);
                        d.push([(1.0 - v) * 0.5, sun]);
                        e.push([
                            tint * (1.0 - green * 0.42),
                            tint,
                            tint * (1.08 - green * 0.35),
                            1.0 - 0.62 * v,
                        ]);
                    }
                    f.extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
                }
                commands
                    .spawn((
                        Mesh3d(meshes.add(mesh(a, b, c, d, e, f))),
                        MeshMaterial3d(nursery.grass.clone()),
                        MeshTag::new(255 | (100 << 8)),
                        Transform::from_translation(middle),
                        NotShadowCaster,
                    ))
                    .id()
            })
            .collect();
        garden.mown.insert(stretch, entities);
    }
}
