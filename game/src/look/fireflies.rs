//! Fireflies over the grass on clear nights. By silver-cocoa-53.

use super::weather::{Lit, Live, Weather};
use crate::{camera::MainCamera, world::TheRoad};
use bevy::{
    asset::{RenderAssetUsages, embedded_asset},
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    platform::collections::HashMap,
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

pub struct FirefliesPlugin;

impl Plugin for FirefliesPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "fireflies.wesl");
        app.add_plugins(MaterialPlugin::<Lit<Fly>>::default())
            .init_resource::<Swarms>()
            .add_systems(Startup, load)
            .add_systems(Update, swarm);
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct Fly {}

impl Material for Fly {
    fn vertex_shader() -> ShaderRef {
        "embedded://long_detour/look/fireflies.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://long_detour/look/fireflies.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        // The shader answers with no cover, so this only adds light.
        AlphaMode::Premultiplied
    }
    fn enable_shadows() -> bool {
        false
    }
    fn enable_prepass() -> bool {
        false
    }
}

#[derive(Resource, Default)]
struct Swarms {
    skin: Handle<Lit<Fly>>,
    out: HashMap<i32, Entity>,
}

fn load(mut skins: ResMut<Assets<Lit<Fly>>>, live: Res<Live>, mut swarms: ResMut<Swarms>) {
    swarms.skin = skins.add(live.lit(Fly {}));
}

/// Metres of road that share a mesh, how many flies each has, and how many stretches there are.
const STRETCH: f32 = 40.0;
const FLIES: u32 = 130;
const AHEAD: i32 = 3;

fn swarm(
    mut commands: Commands,
    weather: Res<Weather>,
    road: Res<TheRoad>,
    camera: Single<&Transform, With<MainCamera>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut swarms: ResMut<Swarms>,
) {
    // By day there are none, and then this is all it costs.
    if weather.night < 0.5 || weather.cloud > 0.6 {
        for (_, entity) in swarms.out.drain() {
            commands.entity(entity).despawn();
        }
        return;
    }
    let s = road.0.nearest(camera.translation.x, camera.translation.z).0;
    let here = (s / STRETCH).floor() as i32;
    swarms.out.retain(|&i, &mut entity| {
        let stays = (here - 1..=here + AHEAD).contains(&i);
        if !stays {
            commands.entity(entity).despawn();
        }
        stays
    });
    // One a frame.
    let Some(i) = (here - 1..=here + AHEAD).find(|i| !swarms.out.contains_key(i)) else {
        return;
    };
    let middle = road.0.at((i as f32 + 0.5) * STRETCH).pos;
    let mesh = flies(&road.0, i, middle);
    let entity = commands
        .spawn((
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(swarms.skin.clone()),
            Transform::from_translation(middle),
            NotShadowCaster,
        ))
        .id();
    swarms.out.insert(i, entity);
}

/// The flies of stretch `i`, around its `middle`.
fn flies(road: &road::Road, i: i32, middle: Vec3) -> Mesh {
    let (mut places, mut owns, mut corners, mut indices) = (vec![], vec![], vec![], vec![]);
    for fly in 0..FLIES {
        let mut seed = (i as u32).wrapping_mul(0x9e37_79b1) ^ fly.wrapping_mul(0x85eb_ca6b);
        let mut random = || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed as f32 / u32::MAX as f32
        };
        random();
        let along = (i as f32 + random()) * STRETCH;
        let out = 6.5 + 22.0 * random().powf(1.4);
        let p = road.beside(along, if random() < 0.5 { -out } else { out });
        let ground = road.ground(p.x, p.z);
        // Not over the lake.
        let water = road.placed(road.index_at(along)).water();
        if ground.surface != road::Surface::Grass
            || water.is_some_and(|water| ground.height < water + 0.2)
        {
            continue;
        }
        let own = [random(), random(), random()];
        let first = places.len() as u32;
        for corner in [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0f32]] {
            places.push((p.with_y(ground.height) - middle).to_array());
            owns.push(own);
            corners.push(corner);
        }
        indices.extend([0, 1, 2, 0, 2, 3].map(|k| first + k));
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, places)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, owns)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, corners)
    .with_inserted_indices(Indices::U32(indices))
}
