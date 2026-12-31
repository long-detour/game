//! The light of a lighthouse: two beams that turn slowly over the water once it's dark, the lamp, its
//! path on the water, and a few lit windows. The tower is in `roadside/lighthouse.rs`.
//!
//! It takes 24 seconds to turn, and swells and fades over seconds: it never flashes.

use crate::{
    drive::{Drive, DriveSet},
    look::{Lit, Live},
    roadside::{LAMP, PANE, WINDOWS, on_wall},
    world::TheRoad,
};
use bevy::{
    asset::{RenderAssetUsages, embedded_asset},
    camera::visibility::NoFrustumCulling,
    light::NotShadowCaster,
    mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};
use road::{Kind, Placed, Road};

pub struct LighthousePlugin;

impl Plugin for LighthousePlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "lighthouse.wesl");
        app.add_plugins(MaterialPlugin::<Lit<Beam>>::default())
            .add_systems(Update, shine.after(DriveSet));
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct Beam {}

impl Material for Beam {
    fn vertex_shader() -> ShaderRef {
        "embedded://long_detour/lighthouse.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://long_detour/lighthouse.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        // The shader answers with no cover, so this only adds light.
        AlphaMode::Premultiplied
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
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

/// The foot of a mile's lighthouse and which way it's turned, if it has one.
fn foot(mile: &Placed) -> Option<Transform> {
    let tower = mile.props().iter().find(|p| p.kind == Kind::Lighthouse)?;
    Some(
        Transform::from_translation(mile.origin + tower.pos)
            .with_rotation(Quat::from_rotation_y(tower.yaw)),
    )
}

/// The one in your mile, or else in the next or the last.
fn nearest(road: &Road, mile: i64) -> Option<(i64, Transform)> {
    [mile, mile + 1, mile - 1]
        .into_iter()
        .find_map(|mile| Some((mile, foot(&road.placed(mile))?)))
}

#[derive(Default)]
struct Shines {
    skin: Option<Handle<Lit<Beam>>>,
    light: Option<(i64, Entity)>,
}

/// Puts the light on the tower you can see.
fn shine(
    mut commands: Commands,
    drive: Res<Drive>,
    (road, live): (Res<TheRoad>, Res<Live>),
    mut meshes: ResMut<Assets<Mesh>>,
    mut skins: ResMut<Assets<Lit<Beam>>>,
    mut shines: Local<Shines>,
) {
    let found = nearest(&road.0, road.0.index_at(drive.s));
    if shines.light.map(|(mile, _)| mile) == found.map(|(mile, _)| mile) {
        return;
    }
    if let Some((_, old)) = shines.light.take() {
        commands.entity(old).despawn();
    }
    let Some((mile, foot)) = found else {
        return;
    };
    let water = road.0.placed(mile).water().unwrap_or(foot.translation.y);
    let skin = shines
        .skin
        .get_or_insert_with(|| skins.add(live.lit(Beam {})))
        .clone();
    let light = commands
        .spawn((
            Mesh3d(meshes.add(light(water - foot.translation.y))),
            MeshMaterial3d(skin),
            foot,
            NotShadowCaster,
            // The shader stretches it far beyond its own corners.
            NoFrustumCulling,
        ))
        .id();
    shines.light = Some((mile, light));
}

/// What a sheet of the mesh is, for the shader.
const GLOW: f32 = 1.0;
const BEAM: f32 = 2.0;
const PATH: f32 = 3.0;
const PANES: f32 = 4.0;

#[derive(Default)]
struct Sheets {
    at: Vec<Vec3>,
    what: Vec<Vec3>,
    uvs: Vec<Vec2>,
    indices: Vec<u32>,
}

impl Sheets {
    /// `parts` squares in a row, all at one place: the shader spreads them.
    fn strip(&mut self, at: Vec3, what: Vec3, parts: u32) {
        let first = self.at.len() as u32;
        for i in 0..=parts {
            for y in [-1.0, 1.0] {
                self.at.push(at);
                self.what.push(what);
                self.uvs.push(Vec2::new(i as f32 / parts as f32, y));
            }
            if i < parts {
                let q = first + i * 2;
                self.indices.extend([q, q + 2, q + 1, q + 1, q + 2, q + 3]);
            }
        }
    }

    fn pane(&mut self, at: Transform) {
        let first = self.at.len() as u32;
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let corner = Vec3::new(x * PANE.x, y * PANE.y, 0.06);
            self.at.push(at.transform_point(corner));
            self.what.push(Vec3::X * PANES);
            self.uvs.push(Vec2::new(x, y));
        }
        self.indices.extend([0, 1, 2, 0, 2, 3].map(|i| first + i));
    }
}

/// `water`: how high it lies, from the tower's foot.
fn light(water: f32) -> Mesh {
    let mut sheets = Sheets::default();
    let lamp = Vec3::Y * LAMP;
    sheets.strip(lamp, Vec3::X * GLOW, 1);
    for half_a_turn in [0.0, 1.0] {
        sheets.strip(lamp, Vec3::new(BEAM, half_a_turn, 0.0), 24);
    }
    sheets.strip(Vec3::Y * water, Vec3::new(PATH, LAMP - water, 0.0), 32);
    for (turn, y) in WINDOWS {
        sheets.pane(on_wall(turn, y));
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, sheets.at)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, sheets.what)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, sheets.uvs)
    .with_inserted_indices(Indices::U32(sheets.indices))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// It stands on dry, even ground, with deep water all round: one has to row there, and can.
    #[test]
    fn stands_on_an_island() {
        let road = Road::default();
        let mut towers = 0;
        for mile in 0..road.len() as i64 {
            let placed = road.placed(mile);
            let Some(foot) = foot(&placed) else { continue };
            towers += 1;
            let (at, water) = (foot.translation, placed.water().expect("water round it"));
            assert!((3.0..8.0).contains(&(at.y - water)), "{at} over {water}");
            let round = |r: f32| {
                (0..48).map(move |k| {
                    let out = Quat::from_rotation_y(k as f32 * std::f32::consts::TAU / 48.0);
                    let p = at + out * Vec3::X * r;
                    road_height(p) - water
                })
            };
            assert!(round(3.0).all(|y| (y + water - at.y).abs() < 0.8));
            assert!(round(12.0).all(|y| y > 1.0), "room to walk round it");
            assert!((40..60).any(|r| round(r as f32).all(|y| y < -2.0)));
        }
        assert!(towers >= 1);
        fn road_height(p: Vec3) -> f32 {
            thread_local!(static ROAD: Road = Road::default());
            ROAD.with(|road| road.height(p.x, p.z))
        }
    }
}
