//! The storm: rain, and lightning over the hills. Where it is, the road says (`Road::storm`).

use crate::{
    camera::MainCamera,
    drive::{Drive, DriveSet},
    look::{Weather, leaves_out},
    sound::Around,
    world::TheRoad,
};
use bevy::{
    asset::{RenderAssetUsages, embedded_asset},
    camera::visibility::NoFrustumCulling,
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};

pub struct StormPlugin;

impl Plugin for StormPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "rain.wesl");
        app.add_plugins(MaterialPlugin::<Rain>::default())
            .init_resource::<Storm>()
            .add_systems(Startup, spawn)
            .add_systems(
                Update,
                (storm, tell, darken, rain, splash, bolt)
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

/// The same number for the same question, 0 to 1.
fn chance(a: u32, b: u32) -> f32 {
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
    time: Res<Time>,
) {
    let storm = &mut *storm;
    let dt = time.delta_secs().min(0.1);
    storm.rain = road.0.storm(drive.s);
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
fn darken(storm: Res<Storm>, drive: Res<Drive>, road: Res<TheRoad>, mut weather: ResMut<Weather>) {
    weather.cloud = road
        .0
        .storm(drive.s + 150.0)
        .max(road.0.storm(drive.s - 60.0));
    weather.wet = (storm.rain * 1.6).min(1.0);
    weather.flash = storm.flash;
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct Rain {
    /// How the camera moves; how much rain.
    #[uniform(0)]
    going: Vec4,
    /// How the drops fall; the light on them.
    #[uniform(1)]
    falling: Vec4,
}

impl Material for Rain {
    fn vertex_shader() -> ShaderRef {
        "embedded://long_road/rain.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://long_road/rain.wesl".into()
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
#[derive(Component)]
struct Splashes;

/// Drops that burst on the asphalt, each for a moment, where the camera sees them.
const SPLASHES: usize = 220;

fn mesh(positions: Vec<[f32; 3]>, uvs: Vec<[f32; 2]>) -> Mesh {
    let quads = positions.len() as u32 / 4;
    let indices = (0..quads).flat_map(|i| [0, 1, 2, 2, 1, 3].map(|k| i * 4 + k));
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_indices(Indices::U32(indices.collect()))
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
    mut plain: ResMut<Assets<StandardMaterial>>,
) {
    let seeds = (0..DROPS as u32).flat_map(|i| [[1, 2, 3].map(|k| chance(i, k)); 4]);
    let corners = [[-1.0, 0.0], [1.0, 0.0], [-1.0, 1.0], [1.0, 1.0]].repeat(DROPS);
    let bare = (NoFrustumCulling, NotShadowCaster, NotShadowReceiver);
    commands.spawn((
        RainMesh,
        Mesh3d(meshes.add(mesh(seeds.collect(), corners))),
        MeshMaterial3d(rains.add(Rain {
            going: Vec4::ZERO,
            falling: FALL.extend(0.4),
        })),
        bare.clone(),
    ));
    commands.spawn((
        Bolt,
        Mesh3d(meshes.add(mesh(vec![[0.0; 3]; 4], vec![[0.0; 2]; 4]))),
        MeshMaterial3d(plain.add(StandardMaterial {
            base_color: Color::BLACK,
            unlit: true,
            fog_enabled: false,
            alpha_mode: AlphaMode::Add,
            cull_mode: None,
            ..default()
        })),
        Transform::default(),
        bare.clone(),
    ));
    commands.spawn((
        Splashes,
        Mesh3d(
            meshes.add(
                mesh(vec![[0.0; 3]; SPLASHES * 4], vec![[0.0; 2]; SPLASHES * 4])
                    .with_inserted_attribute(
                        Mesh::ATTRIBUTE_COLOR,
                        vec![[0.0f32; 4]; SPLASHES * 4],
                    ),
            ),
        ),
        MeshMaterial3d(plain.add(StandardMaterial {
            perceptual_roughness: 1.0,
            reflectance: 0.0,
            alpha_mode: AlphaMode::Blend,
            cull_mode: None,
            ..default()
        })),
        Transform::default(),
        bare,
    ));
}

/// A drop that has burst: where, and how long ago as a part of its life.
#[derive(Clone, Copy)]
struct Splash {
    at: Vec3,
    age: f32,
}

fn splash(
    storm: Res<Storm>,
    drive: Res<Drive>,
    road: Res<TheRoad>,
    camera: Single<&Transform, With<MainCamera>>,
    time: Res<Time>,
    drawn: Single<(&Mesh3d, &mut Visibility), With<Splashes>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut all: Local<Vec<Splash>>,
    mut n: Local<u32>,
    mut without: Local<Option<bool>>,
) {
    let (shape, mut visible) = drawn.into_inner();
    let raining = storm.rain > 0.02 && !*without.get_or_insert_with(|| leaves_out("nosplash"));
    // As with the rain, the shader is made ready at the start.
    visible.set_if_neq(if raining || *n < 120 {
        Visibility::Visible
    } else {
        Visibility::Hidden
    });
    if !raining {
        *n = n.saturating_add(1);
        return;
    }
    const LIFE: f32 = 0.16;
    if all.is_empty() {
        *all = (0..SPLASHES)
            .map(|i| Splash {
                at: Vec3::ZERO,
                age: i as f32 / SPLASHES as f32,
            })
            .collect();
    }
    let count = (storm.rain * SPLASHES as f32) as usize;
    let eye = road.0.nearest(camera.translation.x, camera.translation.z).0;
    let step = time.delta_secs().min(0.1) / LIFE;
    let mut positions = vec![[0.0; 3]; SPLASHES * 4];
    let mut colours = vec![[0.0; 4]; SPLASHES * 4];
    let right = camera.right().as_vec3();
    for (i, splash) in all.iter_mut().take(count).enumerate() {
        splash.age += step;
        if splash.age >= 1.0 || splash.at == Vec3::ZERO {
            splash.age = splash.age.fract();
            *n = n.wrapping_add(1);
            // More of them near, where they can be seen.
            let ahead = 2.0 + 24.0 * chance(*n, 11).powf(1.5);
            // Further along by what the car does meanwhile, or they'd all be behind it.
            let s = eye + ahead + drive.car.vel.length() * LIFE * 0.5;
            let at = road.0.at(s);
            splash.at = at.pos + at.right * (chance(*n, 12) - 0.5) * 2.0 * at.half_width;
        }
        let size = 0.012 + 0.04 * splash.age.sqrt();
        let alpha = 0.32 * (1.0 - splash.age);
        // A little crown, wider at the top.
        let corners = [
            (-right * size * 0.4, 0.0),
            (right * size * 0.4, 0.0),
            (-right * size, 1.0),
            (right * size, 1.0),
        ];
        for (j, (aside, high)) in corners.into_iter().enumerate() {
            let p = splash.at + aside + Vec3::Y * (0.006 + high * size * 0.6);
            positions[i * 4 + j] = p.to_array();
            colours[i * 4 + j] = [0.8, 0.85, 0.95, alpha * (1.0 - high)];
        }
    }
    if let Some(mut shape) = meshes.get_mut(&shape.0) {
        shape.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
        shape.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
    }
}

fn rain(
    storm: Res<Storm>,
    drive: Res<Drive>,
    mut frames: Local<u32>,
    drawn: Single<(&MeshMaterial3d<Rain>, &mut Visibility), With<RainMesh>>,
    mut rains: ResMut<Assets<Rain>>,
    weather: Res<Weather>,
    mut without: Local<Option<bool>>,
) {
    // Drawn, empty, for the first moments, so that its shader is ready before the first drop.
    *frames = frames.saturating_add(1);
    let (material, mut visible) = drawn.into_inner();
    let wanted = if (storm.rain > 0.0 && !*without.get_or_insert_with(|| leaves_out("norain")))
        || *frames < 120
    {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    visible.set_if_neq(wanted);
    if wanted == Visibility::Visible
        && let Some(mut rain) = rains.get_mut(&material.0)
    {
        rain.going = drive.car.vel.extend(storm.rain);
        rain.falling.w = 0.34 * (1.0 - 0.85 * weather.night) + 2.0 * storm.flash;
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
    drawn: Single<(&Mesh3d, &MeshMaterial3d<StandardMaterial>, &mut Visibility), With<Bolt>>,
    mut frames: Local<u32>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    *frames = frames.saturating_add(1);
    let (shape, material, mut visible) = drawn.into_inner();
    if storm.thunder.is_some()
        && let Some(mut shape) = meshes.get_mut(&shape.0)
    {
        let points = path(storm.count, camera.translation, storm.struck);
        let uvs = vec![[0.0; 2]; points.len()];
        *shape = mesh(points, uvs);
    }
    let lit = storm.bolt > 0.0;
    visible.set_if_neq(if lit || *frames < 120 {
        Visibility::Visible
    } else {
        Visibility::Hidden
    });
    if lit && let Some(mut material) = materials.get_mut(&material.0) {
        material.base_color = (LinearRgba::rgb(0.75, 0.82, 1.0) * (14.0 * storm.bolt)).into();
    }
}
