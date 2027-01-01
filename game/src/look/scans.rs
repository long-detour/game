//! What lies and grows close to the road where it begins: scanned rocks, ferns, shrubs and weeds
//! from Poly Haven, packed by `tools/scan.py`. They're laid out a stretch at a time.

use super::{Lit, Live, NOT_MIRRORED, lie::Lie, photo, plants::unit};
use crate::{
    beside::asset, camera::MainCamera, look::ground::Built, quality::Quality, world::TheRoad,
};
use bevy::{
    asset::{RenderAssetUsages, embedded_asset},
    camera::visibility::RenderLayers,
    light::NotShadowCaster,
    mesh::{Indices, MeshTag, MeshVertexBufferLayoutRef, PrimitiveTopology},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    platform::collections::HashMap,
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};
use road::{Road, Surface};
use std::f32::consts::TAU;

pub struct ScansPlugin;

impl Plugin for ScansPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "scans.wesl");
        embedded_asset!(app, "scans_shadow.wesl");
        app.add_plugins(MaterialPlugin::<Lit<Scan>>::default())
            .init_resource::<Laid>()
            .add_systems(Startup, load)
            .add_systems(
                Update,
                (anew.run_if(resource_changed::<Quality>), lay)
                    .chain()
                    .after(Built),
            );
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub(super) struct Scan {
    #[texture(0, dimension = "2d_array")]
    #[sampler(1)]
    pub photo: Handle<Image>,
    #[texture(2, dimension = "2d_array")]
    pub bumps: Handle<Image>,
    /// How much light comes through it, 0 for a stone; how far it sways; how far off it's gone; how
    /// much brighter it is than its photograph.
    #[uniform(3)]
    pub form: Vec4,
}

impl Material for Scan {
    fn vertex_shader() -> ShaderRef {
        "embedded://long_detour/look/scans.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://long_detour/look/scans.wesl".into()
    }
    fn prepass_fragment_shader() -> ShaderRef {
        "embedded://long_detour/look/scans_shadow.wesl".into()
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

/// How a kind of thing is strewn.
struct Strewn {
    /// So many on each side of a stretch, in the normal setting.
    many: f32,
    /// Metres from the road's middle, and how much they crowd towards the near end: 1 evenly.
    from: f32,
    to: f32,
    crowd: f32,
    /// So many on each side under the trees further out in the high setting, simple ones: 0, or its
    /// file has such models.
    under: f32,
    /// How many times its real size, from and to.
    size: (f32, f32),
    /// How far off it's there.
    reach: f32,
    /// Light through it, how far it sways, and how much brighter it is than its photograph.
    leaf: (f32, f32, f32),
}

macro_rules! scans {
    ($($name:literal $strewn:expr),* $(,)?) => {
        [$((
            asset!(concat!("scans/", $name, ".bin")),
            asset!(concat!("scans/", $name, ".webp")),
            asset!(concat!("scans/", $name, "_n.webp")),
            $strewn,
        )),*]
    };
}

const fn strewn(
    (many, under): (f32, f32),
    (from, to, crowd): (f32, f32, f32),
    size: (f32, f32),
    reach: f32,
    leaf: (f32, f32, f32),
) -> Strewn {
    Strewn {
        many,
        under,
        from,
        to,
        crowd,
        size,
        reach,
        leaf,
    }
}

struct Kind {
    models: Vec<Handle<Mesh>>,
    material: Handle<Lit<Scan>>,
    strewn: Strewn,
}

#[derive(Resource)]
struct Kinds(Vec<Kind>);

/// Metres of road in a stretch.
const STRETCH: f32 = 8.0;
/// Only where the trip begins, for now.
const UNTIL: f32 = 800.0;
/// The furthest any of them is there.
const FURTHEST: f32 = 120.0;
/// Metres from the road's middle, where the woods have undergrowth.
const UNDER: (f32, f32) = (20.0, 62.0);

#[derive(Resource, Default)]
struct Laid(HashMap<(i32, usize), Vec<Entity>>);

fn load(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut scans: ResMut<Assets<Lit<Scan>>>,
    live: Res<Live>,
) {
    let all = scans![
        "rock_moss_set_01" strewn((2.0, 0.0), (6.0, 50.0, 1.4), (0.15, 1.3), 120.0, (0.0, 0.0, 1.0)),
        "rock_09" strewn((0.5, 0.0), (8.0, 28.0, 1.0), (2.5, 15.0), 120.0, (0.0, 0.0, 1.0)),
        "namaqualand_boulder_04" strewn((0.35, 0.0), (9.0, 62.0, 0.8), (0.3, 1.5), 120.0, (0.0, 0.0, 1.0)),
        "dead_tree_trunk_02" strewn((0.06, 0.0), (9.0, 26.0, 1.0), (0.8, 1.2), 110.0, (0.0, 0.0, 1.0)),
        "tree_stump_01" strewn((0.05, 0.0), (9.0, 24.0, 1.0), (0.8, 1.3), 90.0, (0.0, 0.0, 1.0)),
        "dry_branches_medium_01" strewn((0.5, 0.0), (5.5, 24.0, 1.2), (0.7, 1.3), 50.0, (0.0, 0.0, 1.0)),
        "fern_02" strewn((2.5, 26.0), (6.5, 24.0, 1.2), (1.3, 2.4), 80.0, (0.5, 0.25, 1.1)),
        "shrub_03" strewn((2.0, 7.0), (6.5, 22.0, 1.3), (1.6, 3.2), 80.0, (0.5, 0.3, 0.7)),
        "weed_plant_02" strewn((3.0, 0.0), (4.9, 8.0, 1.5), (1.6, 2.8), 30.0, (0.4, 0.05, 1.5)),
        "nettle_plant" strewn((2.0, 8.0), (5.2, 12.0, 1.3), (3.0, 5.0), 60.0, (0.5, 0.3, 1.15)),
        "dandelion_01" strewn((2.5, 0.0), (4.8, 9.0, 1.4), (1.6, 2.6), 28.0, (0.5, 0.05, 1.0)),
        "grass_medium_01" strewn((7.0, 0.0), (4.9, 9.0, 1.5), (1.4, 2.8), 34.0, (0.6, 0.3, 2.6)),
        "grass_bermuda_01" strewn((9.0, 0.0), (4.7, 8.0, 1.6), (1.1, 1.7), 26.0, (0.6, 0.2, 1.1)),
    ];
    let kinds = all.map(|(bin, webp, bumps, strewn)| {
        let (through, sway, bright) = strewn.leaf;
        Kind {
            models: models(bin).into_iter().map(|m| meshes.add(m)).collect(),
            material: scans.add(live.lit(Scan {
                photo: images.add(photo::leafy(webp, if through > 0.0 { 0.45 } else { 0.0 })),
                bumps: images.add(photo::layers(&[bumps], false, false)),
                form: Vec4::new(through, sway, strewn.reach, bright),
            })),
            strewn,
        }
    });
    commands.insert_resource(Kinds(kinds.into()));
}

/// The models in one of `tools/scan.py`'s files.
pub(super) fn models(bin: &[u8]) -> Vec<Mesh> {
    let long = |at: usize| u32::from_le_bytes(std::array::from_fn(|i| bin[at + i])) as usize;
    let short = |at: usize| u16::from_le_bytes([bin[at], bin[at + 1]]);
    let mut at = 4;
    (0..long(0))
        .map(|_| {
            let (corners, indices) = (long(at), long(at + 4));
            let half = f32::from_bits(long(at + 8) as u32);
            at += 20;
            let each = || (0..corners).map(|i| at + i * 16);
            let places =
                each().map(|at| [0, 2, 4].map(|i| short(at + i) as i16 as f32 / 32767.0 * half));
            let normals = each().map(|at| [8, 9, 10].map(|i| bin[at + i] as i8 as f32 / 127.0));
            let uvs = each().map(|at| [12, 14].map(|i| short(at + i) as f32 / 65535.0 * 4.0));
            let mut mesh = Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::RENDER_WORLD,
            )
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, places.collect::<Vec<_>>())
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals.collect::<Vec<_>>())
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs.collect::<Vec<_>>());
            at += corners * 16;
            mesh.insert_indices(Indices::U16(
                (0..indices).map(|i| short(at + i * 2)).collect(),
            ));
            at += indices.next_multiple_of(2) * 2;
            mesh
        })
        .collect()
}

/// Another setting has more of them or fewer.
fn anew(mut commands: Commands, mut laid: ResMut<Laid>) {
    for (_, things) in laid.0.drain() {
        things.iter().for_each(|&e| commands.entity(e).despawn());
    }
}

fn lay(
    mut commands: Commands,
    camera: Single<&Transform, With<MainCamera>>,
    (kinds, quality): (Res<Kinds>, Res<Quality>),
    road: Res<TheRoad>,
    mut lie: ResMut<Lie>,
    mut laid: ResMut<Laid>,
) {
    let eye = camera.translation;
    let s = road.0.nearest(eye.x, eye.z).0;
    let near = |stretch: i32, kind: usize| {
        let middle = (stretch as f32 + 0.5) * STRETCH;
        (middle - s).abs() < kinds.0[kind].strewn.reach + STRETCH
    };
    laid.0.retain(|&(stretch, kind), things| {
        let stays = near(stretch, kind);
        if !stays {
            things.iter().for_each(|&e| commands.entity(e).despawn());
        }
        stays
    });
    let first = laid.0.is_empty();
    let here = (s / STRETCH).floor() as i32;
    let far = (FURTHEST / STRETCH) as i32 + 1;
    let mut left = 6;
    for stretch in (here - far).max(0)..=(here + far).min((UNTIL / STRETCH) as i32) {
        for (kind, all) in kinds.0.iter().enumerate() {
            if !near(stretch, kind) || laid.0.contains_key(&(stretch, kind)) {
                continue;
            }
            let plot = Plot {
                road: &road.0,
                stretch,
                kind,
                more: quality.has().grass,
            };
            let things = plot.strew(all, &mut lie, &mut commands);
            laid.0.insert((stretch, kind), things);
            left -= 1;
            // All at once before the first picture, then a few a frame.
            if !first && left == 0 {
                return;
            }
        }
    }
}

struct Plot<'a> {
    road: &'a Road,
    stretch: i32,
    kind: usize,
    more: f32,
}

impl Plot<'_> {
    fn strew(&self, kind: &Kind, lie: &mut Lie, commands: &mut Commands) -> Vec<Entity> {
        let strewn = &kind.strewn;
        // Most of a picture's triangles would be undergrowth: an ordinary laptop draws a third of it.
        let under = strewn.under * (self.more * 0.7 - 0.4).max(0.1);
        let many = [strewn.many * self.more.sqrt(), under].map(|many| many * 2.0);
        let mut things = vec![];
        for (under, many) in [false, true].into_iter().zip(many) {
            for i in 0..many.ceil() as u32 {
                // The others' dice again would put these beside them.
                let i = i + if under { 1000 } else { 0 };
                if (i % 1000) as f32 + self.dice(i, 9) < many {
                    things.extend(self.one((i, under), kind, lie, commands));
                }
            }
        }
        things
    }

    /// 0 to 1 for thing `i`: `k` tells its numbers apart.
    fn dice(&self, i: u32, k: u32) -> f32 {
        unit((self.stretch * 16) as u32 + self.kind as u32, i * 16 + k)
    }

    /// Whether a wall, a fence or a tree stands there.
    fn taken(&self, p: Vec3) -> bool {
        let mut solids = vec![];
        self.road.solids_near(p.x, p.z, 1.0, &mut solids);
        solids.iter().any(|solid| solid.distance(p.xz()) < 0.35)
    }

    fn one(
        &self,
        (i, under): (u32, bool),
        kind: &Kind,
        lie: &mut Lie,
        commands: &mut Commands,
    ) -> Option<Entity> {
        let dice = |k| self.dice(i, k);
        let strewn = &kind.strewn;
        let side = if dice(0) < 0.5 { -1.0 } else { 1.0 };
        let out = if under {
            UNDER.0 + (UNDER.1 - UNDER.0) * dice(1).powf(1.5)
        } else {
            strewn.from + (strewn.to - strewn.from) * dice(1).powf(strewn.crowd)
        };
        let s = (self.stretch as f32 + dice(2)) * STRETCH;
        let p = self.road.beside(s, side * out);
        let ground = self.road.ground(p.x, p.z);
        // Nothing stands in a lay-by.
        let paved = ground.surface != Surface::Grass && out > 5.2;
        let bare = under && lie.wooded(p.x, p.z) < 0.05;
        if paved || bare || self.taken(p) {
            return None;
        }
        let stone = strewn.leaf.0 == 0.0;
        // Small ones are many, and the large ones lie well away from the road.
        let far_out = ((out - 7.0) / 12.0).clamp(0.12, 1.4);
        let taller = if under { 1.35 } else { 1.0 };
        let grown = if stone {
            dice(3).powi(2) * far_out
        } else {
            dice(3)
        };
        let size = strewn.size.0 + (strewn.size.1 - strewn.size.0) * grown;
        let size = size * taller;
        let height = lie
            .drawn(p.x, p.z)
            .filter(|_| out > 16.0)
            .map_or(ground.height, |(height, _)| height);
        let lean = Quat::from_rotation_arc(Vec3::Y, Vec3::Y.lerp(ground.normal, 0.7).normalize());
        let at = Transform::from_translation(p.with_y(height - 0.02))
            .with_rotation(lean * Quat::from_rotation_y(dice(4) * TAU))
            .with_scale(Vec3::splat(size));
        let simple = strewn.under > 0.0;
        let models = kind.models.len() / if simple { 2 } else { 1 };
        let model = ((dice(5) * models as f32) as usize).min(models - 1);
        let model = if simple && (under || out > 17.0) {
            model + models
        } else {
            model
        };
        let sun = lie.sun(self.road, p.x, p.z);
        let woods = lie.woods(p.x, height + 0.2, p.z, 2.0);
        let tint = 0.8 + 0.4 * dice(6);
        let tag = [sun * 255.0, tint * 100.0, woods * 255.0, 255.0].map(|n| n as u8);
        let mut thing = commands.spawn((
            Mesh3d(kind.models[model].clone()),
            MeshMaterial3d(kind.material.clone()),
            MeshTag::new(u32::from_le_bytes(tag)),
            at,
        ));
        // Too small for anyone to miss in a puddle, and most of them for their shadows to be missed.
        if !stone || size < 0.5 {
            thing.insert(RenderLayers::layer(NOT_MIRRORED));
        }
        // Under the trees it's shady as it is.
        if strewn.reach < 50.0 || under {
            thing.insert(NotShadowCaster);
        }
        Some(thing.id())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scan_has_its_models() {
        let all = models(asset!("scans/rock_moss_set_01.bin"));
        assert_eq!(all.len(), 6);
        for mesh in all {
            let corners = mesh.count_vertices();
            let most = mesh.indices().unwrap().iter().max().unwrap();
            assert_eq!(most + 1, corners);
        }
    }
}
