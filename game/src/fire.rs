//! Flames from the exhaust: a short burst when the gearbox changes up or the driver lifts off at high
//! revs, and a few pops after it; and blue ones all the time that the boost pushes. Each puff follows from its number and the time (`fire.wesl`), so
//! only the last few bursts are sent to the graphics card.

use crate::{
    car_body::pipes,
    drive::{Drive, DriveSet},
    early::{Early, Turn},
    look::{NOT_MIRRORED, leaves_out},
    sound::Around,
    sparks::Sparks,
    storm::{chance, mesh},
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
        Render, RenderApp, RenderSystems,
        extract_resource::{ExtractResource, ExtractResourcePlugin},
        render_resource::{
            AsBindGroup, Buffer, BufferDescriptor, BufferUsages, RenderPipelineDescriptor,
            SpecializedMeshPipelineError,
        },
        renderer::{RenderDevice, RenderQueue},
    },
    shader::ShaderRef,
};

pub struct FirePlugin;

impl Plugin for FirePlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "fire.wesl");
        app.add_plugins(MaterialPlugin::<Fire>::default())
            .add_plugins(ExtractResourcePlugin::<Sent>::default())
            .init_resource::<Bursts>()
            .init_resource::<Sent>()
            .add_systems(Startup, spawn)
            .add_systems(Update, (light, burn).chain().after(DriveSet));
        if let Some(render) = app.get_sub_app_mut(RenderApp) {
            render.add_systems(Render, send.in_set(RenderSystems::PrepareResources));
        }
    }
}

/// Puffs of flame, for both sides together, and how many bursts burn at once at most.
const PUFFS: u32 = 220;
const KEPT: usize = 4;
/// Seconds that a puff lives at most: see `fire.wesl`.
const LIVES: f32 = 0.28;
/// Turns a minute of the coupe's engine, and below that unburnt petrol doesn't catch fire.
const HOT: f32 = 4200.0;
/// Seconds from one burst to the next: no more than three flashes a second, with the pops.
const REST: f32 = 0.9;
/// So many vectors, as `Flames` in `fire.wesl`.
const NUMBERS: usize = BEFORE + KEPT + 1;
const BEFORE: usize = 4 + 8;

#[derive(Clone, Copy, Default)]
struct Burst {
    /// Seconds since it began, and how long it burns.
    age: f32,
    lasts: f32,
    strong: f32,
}

#[derive(Resource, Default)]
struct Bursts {
    all: [Burst; KEPT],
    next: usize,
    /// The boost's flame.
    boost: Burst,
    /// Seconds since the last one was lit by the driver, not by another.
    since: f32,
    count: u32,
    /// What the car did a moment ago.
    shifting: bool,
    rpm: f32,
    gas: f32,
}

impl Bursts {
    /// It begins `later` seconds from now.
    fn add(&mut self, later: f32, lasts: f32, strong: f32) {
        self.all[self.next] = Burst {
            age: -later,
            lasts,
            strong,
        };
        self.next = (self.next + 1) % KEPT;
    }

    fn burns(&self) -> bool {
        let all = self.all.iter().chain([&self.boost]);
        all.into_iter()
            .any(|b| b.strong > 0.0 && b.age < b.lasts + LIVES)
    }

    /// As long as it pushes, its end keeps moving away.
    fn push(&mut self, dt: f32, pushed: f32) {
        let on = pushed > 0.3;
        let burnt = self.boost.age < self.boost.lasts;
        if on && !burnt {
            self.boost.age = 0.0;
        }
        self.boost.age += dt;
        self.boost.strong = self.boost.strong.max(pushed);
        if on {
            self.boost.lasts = self.boost.age + 1.0;
        } else if burnt {
            self.boost.lasts = self.boost.age;
        }
    }

    /// How strong the flame is that bursts out in this frame: each has its bang.
    fn bang(&self, dt: f32) -> f32 {
        let new = self.all.iter().filter(|b| (0.0..dt).contains(&b.age));
        new.fold(0.0, |most, b| most.max(b.strong))
    }

    fn step(&mut self, dt: f32, shifting: bool, gas: f32, rpm: f32) -> bool {
        for burst in &mut self.all {
            burst.age += dt;
        }
        self.since += dt;
        let changed = shifting && !self.shifting;
        // The pedal comes up within some frames, so it's compared with where it was lately.
        let lifted = self.gas > 0.6 && gas < 0.25;
        let lit = (changed || lifted) && self.rpm > HOT && self.since > REST;
        if lit {
            self.count += 1;
            let some = |k| chance(self.count, k);
            let (long, two) = (0.16 + 0.12 * some(1), some(2) > 0.4);
            let strong = 0.75 + 0.35 * some(3);
            let (gap, pop) = (0.06 + 0.05 * some(4), 0.05 + 0.03 * some(5));
            self.since = 0.0;
            self.add(0.0, long, strong);
            if lifted {
                self.add(long + gap, pop, strong * 0.8);
                if two {
                    self.add(long + 2.2 * gap + pop, pop, strong * 0.6);
                }
            }
        }
        if lifted || gas > self.gas {
            self.gas = gas;
        } else {
            self.gas -= (self.gas - gas) * (dt * 4.0).min(1.0);
        }
        self.shifting = shifting;
        self.rpm += (rpm - self.rpm) * (dt * 10.0).min(1.0);
        lit
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct Fire {
    /// Written in place: a material that changes gets new buffers each time.
    #[storage(0, read_only, buffer)]
    now: Buffer,
}

impl Material for Fire {
    fn vertex_shader() -> ShaderRef {
        "embedded://long_detour/fire.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://long_detour/fire.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        // A burst hides what's behind it; the boost and the light on the road only add to it.
        AlphaMode::Premultiplied
    }
    /// After what lies on the road: the car's shadow (20) and tyre marks (40) would darken it.
    fn depth_bias(&self) -> f32 {
        60.0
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
struct Flames;

/// What goes into which buffer with this frame. Outside a browser the next frame is worked out while
/// this one is drawn, and written at once, the flames would be a metre ahead of a fast car.
#[derive(Resource, Clone, Default, ExtractResource)]
#[extract_app(RenderApp)]
struct Sent(Option<(Buffer, Vec<u8>)>);

fn send(sent: Option<Res<Sent>>, queue: Res<RenderQueue>) {
    let Some(sent) = sent.filter(|sent| sent.is_changed()) else {
        return;
    };
    if let Some((to, bytes)) = &sent.0 {
        queue.write_buffer(to, 0, bytes);
    }
}

fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut fires: ResMut<Assets<Fire>>,
    device: Res<RenderDevice>,
) {
    // The first two aren't puffs, but the light on the road, one on each side.
    let seeds = (0..PUFFS + 2).flat_map(|i| {
        let side = (i % 2) as f32;
        [[side, chance(i, 51), chance(i, 52)]; 4]
    });
    let corners = (0..PUFFS + 2).flat_map(|i| {
        let kind = if i < 2 { 4.0 } else { 0.0 };
        [[-1.0, -1.0], [1.0, -1.0], [-1.0, 1.0], [1.0, 1.0]].map(|[x, y]| [x + kind, y])
    });
    let now = device.create_buffer(&BufferDescriptor {
        label: Some("fire"),
        size: (NUMBERS * size_of::<Vec4>()) as u64,
        usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    commands.spawn((
        Flames,
        Mesh3d(meshes.add(mesh(seeds.collect(), corners.collect()))),
        MeshMaterial3d(fires.add(Fire { now })),
        Visibility::Hidden,
        RenderLayers::layer(NOT_MIRRORED),
        (NoFrustumCulling, NotShadowCaster, NotShadowReceiver),
    ));
}

fn light(
    (drive, time): (Res<Drive>, Res<Time>),
    mut bursts: ResMut<Bursts>,
    (mut sparks, mut sound): (ResMut<Sparks>, ResMut<Around>),
    mut without: Local<Option<bool>>,
    mut kept: Local<Option<(bool, bool)>>,
) {
    let car = &drive.car;
    let dt = time.delta_secs().min(0.1);
    if dt == 0.0 || drive.empty || *without.get_or_insert_with(|| leaves_out("nofire")) {
        return;
    }
    // For pictures: `burns` and `boosts` keep a flame alight.
    let (burns, boosts) = *kept.get_or_insert_with(|| (leaves_out("burns"), leaves_out("boosts")));
    // A slower engine is as hot in the same part of its range.
    let rpm = car.rpm * car::COUPE.redline / car.make.redline;
    let lit = bursts.step(dt, car.shifting > 0.0, car.throttle, rpm);
    sound.burst = sound.burst.max(bursts.bang(dt));
    if burns {
        bursts.all[0] = Burst {
            age: 0.12,
            lasts: 0.3,
            strong: 1.0,
        };
    }
    bursts.push(dt, if boosts { 1.0 } else { car.pushed });
    // A handful at once; while it's kept alight, one now and then.
    let count = if lit { 6 } else { u32::from(burns) };
    let pose = drive.pose();
    let (pipe, out) = pipes();
    for i in 0..count * 2 {
        let side = Vec3::new(if i % 2 == 0 { -1.0 } else { 1.0 }, 1.0, 1.0);
        let at = pose.transform_point(pipe * side);
        let way = pose.rotation * (out * side);
        sparks.pop(at, car.vel, way, pose.translation.y);
    }
}

/// The corners of a flame's light on the road: it reaches further back than forward, as the flame does.
fn glow(pipe: Vec3, out: Vec3, height: impl Fn(f32, f32) -> f32) -> [Vec3; 4] {
    let flat = out.with_y(0.0).normalize_or(Vec3::Z);
    let beside = Vec3::new(-flat.z, 0.0, flat.x);
    [[-1.0, -1.0], [1.0, -1.0], [-1.0, 1.0], [1.0, 1.0]].map(|[x, y]: [f32; 2]| {
        let at = pipe + flat * (0.55 + y * 1.5) + beside * x * 0.95;
        at.with_y(height(at.x, at.z) + 0.03)
    })
}

fn burn(
    (drive, bursts, early): (Res<Drive>, Res<Bursts>, Early),
    drawn: Single<(&MeshMaterial3d<Fire>, &mut Visibility, &mut Transform), With<Flames>>,
    (fires, road, mut sent): (Res<Assets<Fire>>, Res<TheRoad>, ResMut<Sent>),
) {
    let (material, mut visible, mut place) = drawn.into_inner();
    let burns = bursts.burns();
    visible.set_if_neq(if burns || early.getting_ready(Turn::Fire) {
        Visibility::Visible
    } else {
        Visibility::Hidden
    });
    let Some(fire) = fires.get(&material.0) else {
        return;
    };
    if !visible.is_changed() && !burns {
        return;
    }
    let pose = drive.pose();
    // The shader knows where each puff is. This is for the order in which see-through things are drawn.
    place.translation = pose.translation;
    let (pipe, out) = pipes();
    let mirrored = Vec3::new(-1.0, 1.0, 1.0);
    let mut now = [Vec4::ZERO; NUMBERS];
    now[0] = drive.car.vel.extend(0.0);
    now[1] = pose.transform_point(pipe * mirrored).extend(0.0);
    now[2] = pose.transform_point(pipe).extend(0.0);
    // Which way the right one points. The left one's is turned at the car's middle.
    now[3] = (pose.rotation * out).extend(out.x);
    for (k, side) in [mirrored, Vec3::ONE].into_iter().enumerate() {
        let at = pose.transform_point(pipe * side);
        let corners = glow(at, pose.rotation * (out * side), |x, z| road.0.height(x, z));
        for (to, corner) in now[4 + 4 * k..].iter_mut().zip(corners) {
            *to = corner.extend(0.0);
        }
    }
    for (to, burst) in now[BEFORE..].iter_mut().zip(&bursts.all) {
        *to = Vec4::new(burst.age, burst.lasts, burst.strong, 0.0);
    }
    let boost = bursts.boost;
    now[BEFORE + KEPT] = Vec4::new(boost.age, boost.lasts, boost.strong, 1.0);
    let numbers = now.iter().flat_map(|v| v.to_array());
    let bytes: Vec<u8> = numbers.flat_map(f32::to_le_bytes).collect();
    sent.0 = Some((fire.now.clone(), bytes));
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    /// How many bursts begin within `seconds` if the gas pedal goes like that.
    fn lit(seconds: f32, rpm: f32, gas: impl Fn(f32) -> f32) -> usize {
        let mut bursts = Bursts::default();
        let frames = (seconds / DT) as usize;
        (0..frames)
            .filter(|&i| bursts.step(DT, false, gas(i as f32 * DT), rpm))
            .count()
    }

    #[test]
    fn it_burns_when_the_driver_lifts_off_at_high_revs() {
        let lifts = |t: f32| if t < 2.0 { 1.0 } else { 0.0 };
        assert_eq!(lit(4.0, 5500.0, lifts), 1);
        assert_eq!(lit(4.0, 2500.0, lifts), 0, "not at low ones");
        assert_eq!(lit(4.0, 5500.0, |_| 1.0), 0, "nor under full gas");
    }

    #[test]
    fn the_boost_burns_as_long_as_it_pushes() {
        let mut bursts = Bursts::default();
        assert!(!bursts.burns());
        for _ in 0..180 {
            bursts.push(DT, 1.0);
            assert!(bursts.burns());
        }
        for _ in 0..30 {
            bursts.push(DT, 0.0);
        }
        assert!(!bursts.burns());
    }

    #[test]
    fn dabbing_at_the_pedal_doesnt_make_it_flicker() {
        let dabs = |t: f32| if (t * 5.0).fract() < 0.5 { 1.0 } else { 0.0 };
        assert!(lit(10.0, 6000.0, dabs) <= 12);
    }
}
