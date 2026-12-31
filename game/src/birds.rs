//! Birds that sit on the road and fly up as you come. How they behave is in `birds/flock.rs`; here
//! they're drawn, all in one go: where each is and how its wings stand goes into one small buffer.

mod flock;
mod shape;

use crate::{
    drive::{Drive, DriveSet},
    look::{Lit, Live, Weather, leaves_out},
    sound::Around,
    traffic::Others,
    world::TheRoad,
};
use bevy::{
    asset::embedded_asset,
    camera::visibility::NoFrustumCulling,
    light::NotShadowCaster,
    mesh::MeshVertexBufferLayoutRef,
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
use flock::{BIRDS, Flock};

pub struct BirdsPlugin;

impl Plugin for BirdsPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "birds.wesl");
        app.add_plugins(MaterialPlugin::<Lit<Birds>>::default())
            .init_resource::<Near>()
            .add_systems(Startup, spawn)
            .add_systems(Update, (settle, live, draw).chain().after(DriveSet));
    }
}

/// The one flock that's near, if any.
#[derive(Resource, Default)]
struct Near(Option<Flock>);

/// After this many seconds in the air they're gone.
const GONE: f32 = 25.0;
/// Another car frightens them only this near to you, metres; farther off you'd find them all gone.
const WITNESS: f32 = 120.0;
/// How far your horn carries, metres.
const HOOT: f32 = 110.0;

/// Chooses the flock: the next one ahead, once the last is far behind.
fn settle(
    drive: Res<Drive>,
    road: Res<TheRoad>,
    weather: Res<Weather>,
    mut near: ResMut<Near>,
    mut last: Local<Option<i32>>,
) {
    if weather.night > 0.5 {
        (near.0, *last) = (None, None);
        return;
    }
    let done = near.0.as_ref().is_none_or(|flock| {
        let ahead = flock.s - drive.s;
        !(-200.0..950.0).contains(&ahead) || flock.fled.is_some_and(|t| t > GONE)
    });
    let k = flock::next(drive.s);
    if done && *last != Some(k) {
        *last = Some(k);
        near.0 = Flock::settle(&road.0, k);
    }
}

fn live(
    drive: Res<Drive>,
    others: Option<Res<Others>>,
    time: Res<Time>,
    mut around: ResMut<Around>,
    mut near: ResMut<Near>,
) {
    around.now.wings = 0.0;
    let Some(flock) = &mut near.0 else { return };
    let you = drive.car.pos;
    let far = you.distance(flock.middle);
    // On foot you get closer than any car.
    let creeps = others.as_ref().and_then(|others| others.0.afoot);
    let others = others.iter().flat_map(|others| &others.0.others);
    if flock.fears(you, drive.car.vel)
        || (around.now.horn > 0.0 && far < HOOT)
        || creeps.is_some_and(|you| you.distance(flock.middle) < 7.5)
        || (far < WITNESS
            && others
                .into_iter()
                .any(|other| flock.fears(other.car.pos, other.car.vel)))
    {
        flock.flee();
    }
    flock.live(time.delta_secs().min(0.05));
    if let Some(t) = flock.fled {
        around.now.wings = (-t * 1.1).exp() * (14.0 / far.max(14.0));
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct Birds {
    /// What they are, then for each: place and wings, direction and how far they're spread.
    #[storage(0, read_only, buffer)]
    now: Buffer,
}

impl Material for Birds {
    fn vertex_shader() -> ShaderRef {
        "embedded://long_detour/birds.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://long_detour/birds.wesl".into()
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

fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut skins: ResMut<Assets<Lit<Birds>>>,
    live: Res<Live>,
    device: Res<RenderDevice>,
) {
    let now = device.create_buffer(&BufferDescriptor {
        label: Some("birds"),
        size: ((1 + 2 * BIRDS) * size_of::<Vec4>()) as u64,
        usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    commands.spawn((
        Mesh3d(meshes.add(shape::all())),
        MeshMaterial3d(skins.add(live.lit(Birds { now }))),
        Transform::default(),
        Visibility::Visible,
        NoFrustumCulling,
        NotShadowCaster,
    ));
}

fn draw(
    near: Res<Near>,
    drawn: Single<(&MeshMaterial3d<Lit<Birds>>, &mut Visibility)>,
    (skins, queue): (Res<Assets<Lit<Birds>>>, Res<RenderQueue>),
    mut frames: Local<u32>,
    mut without: Local<Option<bool>>,
) {
    // Drawn for the first moments in any case, so that the first flock doesn't wait for a shader.
    *frames = frames.saturating_add(1);
    let (skin, mut visible) = drawn.into_inner();
    let without = *without.get_or_insert_with(|| leaves_out("nobirds"));
    let flock = near.0.as_ref().filter(|_| !without);
    visible.set_if_neq(if flock.is_some() || *frames < 120 {
        Visibility::Visible
    } else {
        Visibility::Hidden
    });
    let (Some(flock), Some(skin)) = (flock, skins.get(&skin.0)) else {
        return;
    };
    let mut bytes = Vec::with_capacity((1 + 2 * BIRDS) * size_of::<Vec4>());
    let mut put = |v: Vec4| bytes.extend(v.to_array().iter().flat_map(|n| n.to_le_bytes()));
    put(Vec4::new(f32::from(u8::from(flock.gulls)), 0.0, 0.0, 0.0));
    for bird in &flock.birds {
        put(bird.at.extend(bird.flap));
        put(bird.ahead.extend(bird.spread));
    }
    queue.write_buffer(&skin.base.now, 0, &bytes);
}
