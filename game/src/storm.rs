//! The storm: rain, and lightning over the hills. Where it is, the road says (`Road::storm`).

mod water;

use crate::{
    camera::MainCamera,
    drive::{Drive, DriveSet},
    early::{Early, Turn},
    front::Light,
    glow::{Glow, shape},
    look::{Always, NOT_MIRRORED, Weather, leaves_out},
    sound::Around,
    world::TheRoad,
};
use bevy::{
    asset::{RenderAssetUsages, embedded_asset},
    camera::visibility::{NoFrustumCulling, RenderLayers},
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::{
        render_resource::{
            AsBindGroup, Buffer, BufferDescriptor, BufferUsages, RenderPipelineDescriptor,
            SpecializedMeshPipelineError,
        },
        renderer::{RenderDevice, RenderQueue},
    },
    shader::ShaderRef,
};

pub struct StormPlugin;

impl Plugin for StormPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "rain.wesl");
        app.add_plugins((MaterialPlugin::<Rain>::default(), water::WaterPlugin))
            .init_resource::<Storm>()
            .add_systems(Startup, spawn)
            .add_systems(
                Update,
                (storm, tell, darken, rain, water::water, bolt)
                    .chain()
                    .after(DriveSet),
            );
    }
}

/// The storm where the car is.
#[derive(Resource)]
pub struct Storm {
    /// 0 to 1.
    pub rain: f32,
    /// The lightning's light on everything, 0 to 1. It comes once and fades: a whole picture that
    /// flickers in the dark can give some people a seizure.
    pub flash: f32,
    /// The bolt's own light, which flickers.
    bolt: f32,
    /// Metres to a flash that began in this frame.
    pub thunder: Option<f32>,
    /// Seconds since the last flash began, and until the next.
    since: f32,
    next: f32,
    /// Where the last one struck.
    struck: Vec3,
    count: u32,
}

impl Default for Storm {
    fn default() -> Self {
        Self {
            rain: 0.0,
            flash: 0.0,
            bolt: 0.0,
            thunder: None,
            since: 99.0,
            next: 0.1,
            struck: Vec3::ZERO,
            count: 0,
        }
    }
}

/// How the drops fall, with the wind.
const FALL: Vec3 = Vec3::new(2.6, -9.0, 1.4);
const DROPS: usize = 9000;
/// Metres from the start, and the road begins to dry.
const DRY_FROM: f32 = 700.0;

/// The same number for the same question, 0 to 1.
pub fn chance(a: u32, b: u32) -> f32 {
    let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    ((h ^ (h >> 15)) >> 8) as f32 / 16_777_215.0
}

fn storm(
    mut storm: ResMut<Storm>,
    drive: Res<Drive>,
    road: Res<TheRoad>,
    camera: Single<&Transform, With<MainCamera>>,
    (time, light): (Res<Time>, Res<Light>),
    always: Option<Res<Always>>,
) {
    let storm = &mut *storm;
    let dt = time.delta_secs().min(0.1);
    storm.rain = always.map_or_else(
        || {
            let grey = light.dull().max(drive.grey());
            road.0.storm(drive.s).max(Always::grey(grey).rain)
        },
        |always| always.rain,
    );
    storm.thunder = None;
    storm.since += dt;
    if storm.rain > 0.35 {
        storm.next -= dt;
    }
    if storm.next <= 0.0 {
        storm.count += 1;
        let n = storm.count;
        storm.since = 0.0;
        storm.next = 3.5 + 8.0 * chance(n, 1);
        // Mostly where one looks, or nobody would see it.
        let ahead = camera.forward().with_y(0.0).normalize_or(Vec3::NEG_Z);
        let turn = Quat::from_rotation_y((chance(n, 2) - 0.5) * 1.3);
        let far = 700.0 + 1700.0 * chance(n, 3);
        storm.struck = (camera.translation + turn * ahead * far).with_y(drive.car.pos.y - 60.0);
        storm.thunder = Some(far);
    }
    // It flickers: a strike, and two weaker ones along the same path.
    let t = storm.since;
    let strike = |from: f32, fade: f32| {
        if t < from {
            0.0
        } else {
            (-(t - from) / fade).exp()
        }
    };
    let seen = |light: f32| if light < 0.004 { 0.0 } else { light.min(1.0) };
    storm.bolt = seen(strike(0.0, 0.05) + 0.7 * strike(0.11, 0.05) + 0.5 * strike(0.24, 0.12));
    storm.flash = seen(0.8 * strike(0.0, 0.22));
}

/// The storm's part of what's heard.
fn tell(storm: Res<Storm>, mut around: ResMut<Around>) {
    around.now.rain = storm.rain;
    if let Some(metres) = storm.thunder {
        around.thunder(metres);
    }
}

/// The storm's part of the light. The cloud reaches further than the rain, so that one sees it
/// coming; the road is wet where it rains.
fn darken(
    storm: Res<Storm>,
    drive: Res<Drive>,
    (road, light): (Res<TheRoad>, Res<Light>),
    mut weather: ResMut<Weather>,
    always: Option<Res<Always>>,
) {
    if let Some(always) = always {
        *weather = always.weather;
        return;
    }
    weather.cloud = road
        .0
        .storm(drive.s + 150.0)
        .max(road.0.storm(drive.s - 60.0));
    // Where the trip begins it has just rained, and the sun is back.
    let fresh = 1.0 - ((drive.s - DRY_FROM) / 400.0).clamp(0.0, 1.0);
    let (cloud, wet) = light.day(0.22 * fresh, fresh);
    // By the race track it's a grey day.
    let grey = drive.grey();
    let (cloud, wet) = (cloud.max(grey), wet.max(grey));
    // A storm is darker than any dull day, and takes its place.
    weather.dull = light.dull().max(grey) * (1.0 - weather.cloud);
    weather.cloud = weather.cloud.max(cloud);
    weather.wet = (storm.rain * 1.6).min(1.0).max(wet);
    weather.flash = storm.flash;
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct Rain {
    /// How the camera moves and how much rain; how the drops fall and the light on them. Written in
    /// place: a material that changes gets new buffers each time.
    #[storage(0, read_only, buffer)]
    now: Buffer,
}

impl Material for Rain {
    fn vertex_shader() -> ShaderRef {
        "embedded://long_detour/rain.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://long_detour/rain.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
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

#[derive(Component)]
struct RainMesh;
#[derive(Component)]
struct Bolt;

/// Four corners after four make a strip of light.
fn strips(points: Vec<[f32; 3]>) -> Mesh {
    let (white, corners) = (vec![[1.0; 4]; points.len()], corners(points.len()));
    shape(points, white, corners)
}

fn corners(points: usize) -> Vec<u32> {
    let quads = points as u32 / 4;
    let all = (0..quads).flat_map(|i| [0, 1, 2, 2, 1, 3].map(|k| i * 4 + k));
    all.collect()
}

pub fn mesh(positions: Vec<[f32; 3]>, uvs: Vec<[f32; 2]>) -> Mesh {
    let indices = corners(positions.len());
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_indices(Indices::U32(indices))
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_NORMAL,
        vec![[0.0f32, 1.0, 0.0]; positions.len()],
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
}

fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut rains: ResMut<Assets<Rain>>,
    mut glows: ResMut<Assets<Glow>>,
    device: Res<RenderDevice>,
) {
    let seeds = (0..DROPS as u32).flat_map(|i| [[1, 2, 3].map(|k| chance(i, k)); 4]);
    let corners = [[-1.0, 0.0], [1.0, 0.0], [-1.0, 1.0], [1.0, 1.0]].repeat(DROPS);
    let bare = (
        RenderLayers::layer(NOT_MIRRORED),
        NoFrustumCulling,
        NotShadowCaster,
        NotShadowReceiver,
    );
    let now = device.create_buffer(&BufferDescriptor {
        label: Some("rain"),
        size: 2 * size_of::<Vec4>() as u64,
        usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    commands.spawn((
        RainMesh,
        Mesh3d(meshes.add(mesh(seeds.collect(), corners))),
        MeshMaterial3d(rains.add(Rain { now })),
        bare.clone(),
    ));
    commands.spawn((
        Bolt,
        Mesh3d(meshes.add(strips(vec![[0.0; 3]; 4]))),
        MeshMaterial3d(glows.add(Glow {
            colour: LinearRgba::BLACK,
        })),
        Transform::default(),
        bare,
    ));
}

fn rain(
    storm: Res<Storm>,
    drive: Res<Drive>,
    early: Early,
    drawn: Single<(&MeshMaterial3d<Rain>, &mut Visibility), With<RainMesh>>,
    (rains, queue): (Res<Assets<Rain>>, Res<RenderQueue>),
    weather: Res<Weather>,
    mut without: Local<Option<bool>>,
) {
    let (material, mut visible) = drawn.into_inner();
    let wanted = if (storm.rain > 0.0 && !*without.get_or_insert_with(|| leaves_out("norain")))
        || early.getting_ready(Turn::Rain)
    {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    visible.set_if_neq(wanted);
    if wanted == Visibility::Visible
        && let Some(rain) = rains.get(&material.0)
    {
        let light = 0.34 * (1.0 - 0.85 * weather.night) + 0.5 * storm.flash;
        let now = [drive.car.vel.extend(storm.rain), FALL.extend(light)];
        let numbers = now.iter().flat_map(|v| v.to_array());
        let bytes: Vec<u8> = numbers.flat_map(f32::to_le_bytes).collect();
        queue.write_buffer(&rain.now, 0, &bytes);
    }
}

/// A crooked line from the cloud to the ground, with a few branches, as flat strips facing `eye`.
fn path(n: u32, eye: Vec3, foot: Vec3) -> Vec<[f32; 3]> {
    const STEPS: u32 = 22;
    const HIGH: f32 = 620.0;
    let mut out = vec![];
    let across = (foot - eye).cross(Vec3::Y).normalize_or(Vec3::X);
    // As wide in the picture at any distance.
    let wide = eye.distance(foot) * 0.0011;
    let mut strip = |a: Vec3, b: Vec3, wide: f32| {
        for p in [a, b] {
            out.push((p - across * wide).to_array());
            out.push((p + across * wide).to_array());
        }
    };
    let mut at = foot + Vec3::Y * HIGH + across * (chance(n, 90) - 0.5) * 240.0;
    for i in 0..STEPS {
        let left = (STEPS - i) as f32;
        let jag = across * (chance(n, 100 + i) - 0.5) * 62.0;
        let next = at + (foot - at) / left + jag * (left - 1.0).min(1.0);
        strip(at, next, wide);
        if chance(n, 200 + i) > 0.72 && i > 3 {
            let lean = (chance(n, 300 + i) - 0.5) * 2.0;
            let mut from = next;
            for k in 0..5 {
                let to = from + across * (lean * 24.0 + (chance(n, 400 + i * 8 + k) - 0.5) * 26.0)
                    - Vec3::Y * 19.0;
                strip(from, to, wide * (0.5 - 0.08 * k as f32));
                from = to;
            }
        }
        at = next;
    }
    out
}

fn bolt(
    storm: Res<Storm>,
    camera: Single<&Transform, With<MainCamera>>,
    drawn: Single<(&Mesh3d, &MeshMaterial3d<Glow>, &mut Visibility), With<Bolt>>,
    early: Early,
    mut meshes: ResMut<Assets<Mesh>>,
    mut glows: ResMut<Assets<Glow>>,
) {
    let (shape, material, mut visible) = drawn.into_inner();
    if storm.thunder.is_some()
        && let Some(mut shape) = meshes.get_mut(&shape.0)
    {
        let points = path(storm.count, camera.translation, storm.struck);
        *shape = strips(points);
    }
    let lit = storm.bolt > 0.0;
    visible.set_if_neq(if lit || early.getting_ready(Turn::Glow) {
        Visibility::Visible
    } else {
        Visibility::Hidden
    });
    if lit && let Some(mut material) = glows.get_mut(&material.0) {
        material.colour = LinearRgba::rgb(0.75, 0.82, 1.0) * (14.0 * storm.bolt);
    }
}
