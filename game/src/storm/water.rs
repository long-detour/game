//! Drops that burst on the road, and spray behind the wheels. The graphics card works out where
//! each one is, from its number and the time (`water.wesl`): from here it only hears once a frame
//! how the car and the road lie. Meshes written anew each frame cost 10 ms of it.

use super::{Storm, chance, mesh};
use crate::{
    camera::MainCamera,
    drive::Drive,
    look::{Lit, Live, NOT_MIRRORED, leaves_out},
    world::TheRoad,
};
use bevy::{
    asset::embedded_asset,
    camera::visibility::{NoFrustumCulling, RenderLayers},
    light::{NotShadowCaster, NotShadowReceiver},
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
use road::Surface;

pub struct WaterPlugin;

impl Plugin for WaterPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "water.wesl");
        app.add_plugins(MaterialPlugin::<Lit<Water>>::default())
            .add_systems(Startup, spawn);
    }
}

const BURSTS: u32 = 450;
/// For each wheel.
const SPRAY: u32 = 30;
/// Points along the road, and metres from one to the next, as in the shader.
const POINTS: usize = 16;
const STEP: f32 = 2.0;

/// What the shader hears: going, turning, four wheels, the road's middle, and its edge. It's all
/// described there.
const NUMBERS: usize = 6 + 2 * POINTS;

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct Water {
    /// Written in place: a material that changes gets a new buffer each time.
    #[storage(0, read_only, buffer)]
    now: Buffer,
}

impl Material for Water {
    fn vertex_shader() -> ShaderRef {
        "embedded://long_detour/storm/water.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://long_detour/storm/water.wesl".into()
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
pub struct WaterMesh;

fn spawn(
    mut commands: Commands,
    (live, device): (Res<Live>, Res<RenderDevice>),
    mut meshes: ResMut<Assets<Mesh>>,
    mut waters: ResMut<Assets<Lit<Water>>>,
) {
    let bursts = if leaves_out("nosplash") { 0 } else { BURSTS };
    let sprays = if leaves_out("nospray") { 0 } else { SPRAY * 4 };
    let count = bursts + sprays;
    let seeds = (0..count).flat_map(|i| [[21, 22, 23].map(|k| chance(i, k)); 4]);
    let corners = (0..count).flat_map(|i| {
        let kind = if i < bursts { 0.0 } else { 4.0 };
        [[-1.0, 0.0], [1.0, 0.0], [-1.0, 1.0], [1.0, 1.0]].map(|[x, y]| [x + kind, y])
    });
    let wheels: Vec<[f32; 3]> = (0..count)
        .flat_map(|i| [[0.0, (i % 4) as f32, 0.0]; 4])
        .collect();
    let drawn = mesh(seeds.collect(), corners.collect())
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, wheels);
    let now = device.create_buffer(&BufferDescriptor {
        label: Some("water"),
        size: (NUMBERS * size_of::<Vec4>()) as u64,
        usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    commands.spawn((
        WaterMesh,
        Mesh3d(meshes.add(drawn)),
        MeshMaterial3d(waters.add(live.lit(Water { now }))),
        RenderLayers::layer(NOT_MIRRORED),
        (NoFrustumCulling, NotShadowCaster, NotShadowReceiver),
    ));
}

/// What it was a frame ago.
#[derive(Default)]
pub struct Before {
    frames: u32,
    vel: Vec3,
    turning: Vec3,
    thrown: [f32; 4],
}

pub fn water(
    (storm, drive, road, time): (Res<Storm>, Res<Drive>, Res<TheRoad>, Res<Time>),
    camera: Single<&Transform, With<MainCamera>>,
    drawn: Single<(&MeshMaterial3d<Lit<Water>>, &mut Visibility), With<WaterMesh>>,
    (waters, queue): (Res<Assets<Lit<Water>>>, Res<RenderQueue>),
    mut before: Local<Before>,
) {
    let (material, mut visible) = drawn.into_inner();
    // Drawn, empty, for the first moments, so that its shader is ready before the first drop.
    before.frames = before.frames.saturating_add(1);
    let wanted = if storm.rain > 0.0 || before.frames < 120 {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    visible.set_if_neq(wanted);
    let Some(water) = waters.get(&material.0).filter(|_| storm.rain > 0.0) else {
        return;
    };
    let mut now = [Vec4::ZERO; NUMBERS];
    let dt = time.delta_secs().clamp(0.001, 0.1);
    let soon = (dt * 8.0).min(1.0);
    let vel = drive.car.vel;
    let change = ((vel - before.vel) / dt).clamp_length_max(15.0);
    before.turning = before.turning.lerp(change, soon);
    before.vel = vel;
    now[0] = vel.extend(storm.rain);
    let eye = road.0.nearest(camera.translation.x, camera.translation.z).0;
    now[1] = before.turning.extend(eye.rem_euclid(30.0));
    for i in 0..4 {
        before.thrown[i] += (thrown(&drive, &road, i, storm.rain) - before.thrown[i]) * soon;
        now[2 + i] = drive.car.wheels[i].contact.extend(before.thrown[i]);
    }
    for i in 0..POINTS {
        let at = road.0.at(eye + i as f32 * STEP);
        now[6 + i] = (at.pos + at.up * 0.01).extend(0.0);
        now[6 + POINTS + i] = (at.right * at.half_width).extend(0.0);
    }
    let numbers = now.iter().flat_map(|v| v.to_array());
    let bytes: Vec<u8> = numbers.flat_map(f32::to_le_bytes).collect();
    queue.write_buffer(&water.base.now, 0, &bytes);
}

/// How much spray a wheel throws up, 0 to 1: faster is more, and a puddle much more.
fn thrown(drive: &Drive, road: &TheRoad, wheel: usize, rain: f32) -> f32 {
    let wheel = &drive.car.wheels[wheel];
    let ground = road.0.ground(wheel.contact.x, wheel.contact.z);
    if wheel.load < 100.0 || ground.surface != Surface::Asphalt {
        return 0.0;
    }
    let fast = ((drive.car.vel.length() - 5.0) / 20.0).clamp(0.0, 1.2);
    let deep = (road.0.puddle(ground.s, ground.lateral) * 3.0).min(1.0);
    (rain * fast * (0.6 + 0.4 * deep)).min(1.0)
}
