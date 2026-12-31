//! Fireworks over the fjord, from the far shore behind the lighthouse. Around New Year whenever you
//! come there at night, else on every third lap. `?try=fireworks` has them at once.
//!
//! When each goes up is decided here; where its sparks fly is worked out in `fireworks.wesl`, all in
//! one draw. Soft and slow, so that nothing flashes: `tools/flashes.sh` drives past them.

use crate::{
    camera::MainCamera,
    drive::{Drive, DriveSet},
    look::{Lit, Live, NOT_MIRRORED, Weather, leaves_out},
    sound::Around,
    world::TheRoad,
};
use bevy::{
    asset::{RenderAssetUsages, embedded_asset},
    camera::visibility::{NoFrustumCulling, RenderLayers},
    light::NotShadowCaster,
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
use road::{Kind, Road};

pub struct FireworksPlugin;

impl Plugin for FireworksPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "fireworks.wesl");
        app.add_plugins(MaterialPlugin::<Lit<Sparks>>::default())
            .init_resource::<Show>()
            .add_systems(Startup, spawn)
            .add_systems(Update, (go_on, draw).chain().after(DriveSet));
    }
}

/// So many can be in the air at once, each of so many sparks.
const SHELLS: usize = 6;
const SPARKS: u32 = 120;
/// Seconds on the way up, and until the last spark is out. The shader has the same.
const UP: f32 = 2.2;
const OUT: f32 = UP + 3.6;
/// Seconds a show takes, and its last part, when they come closer together.
const LONG: f32 = 75.0;
const FINALE: f32 = 12.0;
/// How far into the mile the fjord comes into view, metres.
const VIEW: f32 = 860.0;

const COLOURS: [[f32; 3]; 6] = [
    [1.0, 0.55, 0.15],
    [1.0, 0.10, 0.07],
    [0.12, 0.95, 0.25],
    [0.12, 0.32, 1.0],
    [0.72, 0.13, 1.0],
    [1.0, 0.88, 0.72],
];

#[derive(Clone, Copy)]
struct Shell {
    /// Where it bursts.
    at: Vec3,
    /// Seconds since it went up.
    age: f32,
    colour: Vec3,
    /// 0 a ball, 1 a willow that hangs down, 2 a ring, 3 a heart.
    kind: f32,
    /// How far its sparks fly, metres.
    size: f32,
    seed: f32,
}

/// Where they go up: over this place on the water, along the far shore.
#[derive(Clone, Copy)]
struct Stage {
    middle: Vec3,
    /// To the right, as one sees it from the road.
    right: Vec3,
}

#[derive(Resource, Default)]
struct Show {
    stage: Option<Stage>,
    /// Seconds since it began.
    clock: f32,
    next: f32,
    count: u32,
    shells: [Option<Shell>; SHELLS],
    /// The last mile it was in, so that each visit has one.
    was: Option<i64>,
}

/// 0 to 1, the same for the same two numbers.
fn dice(count: u32, which: u32) -> f32 {
    let mut x = count.wrapping_mul(0x9E37_79B9) ^ which.wrapping_mul(0x85EB_CA6B) ^ 0x2F2F;
    x = (x ^ (x >> 15)).wrapping_mul(0x2C1B_3C6D);
    x = (x ^ (x >> 12)).wrapping_mul(0x297A_2D39);
    (x ^ (x >> 15)) as f32 / u32::MAX as f32
}

/// Behind a mile's lighthouse, near the far shore.
fn stage(road: &Road, mile: i64) -> Option<Stage> {
    let placed = road.placed(mile);
    let tower = placed.props().iter().find(|p| p.kind == Kind::Lighthouse)?;
    let tower = placed.origin + tower.pos;
    let (s, lateral) = road.nearest(tower.x, tower.z);
    let away = (road.at(s).right * lateral.signum())
        .with_y(0.0)
        .normalize();
    Some(Stage {
        middle: (tower + away * 230.0).with_y(placed.water()?),
        right: away.cross(Vec3::Y),
    })
}

impl Shell {
    fn new(stage: &Stage, count: u32) -> Self {
        let roll = |which| dice(count, which);
        let kind = match roll(0) {
            r if r < 0.50 => 0.0,
            r if r < 0.75 => 1.0,
            r if r < 0.90 => 2.0,
            _ => 3.0,
        };
        let colour = match kind {
            1.0 => 0,
            3.0 => 1,
            // Never the same twice in a row.
            _ => (count as usize * 2 + (roll(1) * 1.99) as usize) % 6,
        };
        Self {
            at: stage.middle
                + stage.right * (roll(2) - 0.5) * 300.0
                + Vec3::Y * (100.0 + 60.0 * roll(3)),
            age: 0.0,
            colour: COLOURS[colour].into(),
            kind,
            size: 52.0 + 24.0 * roll(4),
            seed: roll(5) * 100.0,
        }
    }
}

impl Show {
    /// Goes on for `dt` seconds, and says where shells burst just now.
    fn step(&mut self, dt: f32, endless: bool, mut bursts: impl FnMut(Vec3)) {
        for slot in &mut self.shells {
            if let Some(shell) = slot {
                let before = shell.age;
                shell.age += dt;
                if before < UP && shell.age >= UP {
                    bursts(shell.at);
                }
                if shell.age > OUT {
                    *slot = None;
                }
            }
        }
        let Some(stage) = &self.stage else { return };
        self.clock += dt;
        self.next -= dt;
        if endless && self.clock > LONG {
            // A breath, and once more.
            (self.clock, self.next) = (0.0, 7.0);
        }
        if self.clock > LONG {
            self.stage = None;
        } else if self.next <= 0.0
            && let Some(free) = self.shells.iter_mut().find(|slot| slot.is_none())
        {
            self.count += 1;
            *free = Some(Shell::new(stage, self.count));
            let finale = self.clock > LONG - FINALE;
            let (least, more) = if finale { (0.7, 0.5) } else { (1.5, 2.2) };
            self.next = least + more * dice(self.count, 9);
        }
    }

    fn on(&self) -> bool {
        self.shells.iter().any(Option::is_some)
    }
}

/// From the day before New Year's Eve until the first days of January.
#[cfg(target_arch = "wasm32")]
fn new_year() -> bool {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = longDetourNewYear)]
        fn long_detour_new_year() -> bool;
    }
    long_detour_new_year()
}

/// Pictures look the same all year round.
#[cfg(not(target_arch = "wasm32"))]
fn new_year() -> bool {
    false
}

fn go_on(
    (drive, road, weather): (Res<Drive>, Res<TheRoad>, Res<Weather>),
    time: Res<Time<Virtual>>,
    camera: Single<&Transform, With<MainCamera>>,
    mut around: ResMut<Around>,
    mut show: ResMut<Show>,
    mut asked: Local<Option<(bool, bool)>>,
) {
    let (now, festive) = *asked.get_or_insert_with(|| (leaves_out("fireworks"), new_year()));
    let mile = road.0.index_at(drive.s);
    let into = drive.s - mile as f32 * road::MILE;
    let dark = weather.night > 0.75 && weather.cloud < 0.5;
    if show.was != Some(mile) && into > VIEW && dark {
        show.was = Some(mile);
        let lap = mile.div_euclid(road.0.len() as i64);
        if now || festive || lap.rem_euclid(3) == 2 {
            (show.stage, show.clock, show.next) = (stage(&road.0, mile), 0.0, 1.0);
            if now {
                // Soon comes the finale, for pictures and for the flash check.
                show.clock = LONG - FINALE - 5.0;
            }
        }
    } else if show.was.is_some_and(|was| was != mile) {
        (show.was, show.stage) = (None, None);
    }
    let eye = camera.translation;
    show.step(time.delta_secs().min(0.1), now || festive, |at| {
        around.bang(at.distance(eye));
    });
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct Sparks {
    /// The water's height and which way is right; then for each shell what `Shell` says.
    #[storage(0, read_only, buffer)]
    now: Buffer,
}

impl Material for Sparks {
    fn vertex_shader() -> ShaderRef {
        "embedded://long_detour/fireworks.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://long_detour/fireworks.wesl".into()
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

/// A square for each spark, and one for its light on the water. normal: which shell, which spark,
/// and 1 on the water.
fn sparks() -> Mesh {
    let (mut what, mut uvs, mut indices) = (vec![], vec![], vec![]);
    for mirrored in [0.0, 1.0] {
        for shell in 0..SHELLS {
            for spark in 0..SPARKS {
                let first = what.len() as u32;
                for corner in [[0.0, -1.0], [1.0, -1.0], [1.0, 1.0], [0.0, 1.0]] {
                    what.push([shell as f32, spark as f32, mirrored]);
                    uvs.push(corner);
                }
                indices.extend([0, 1, 2, 0, 2, 3].map(|i| first + i));
            }
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0f32; 3]; what.len()])
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, what)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_indices(Indices::U32(indices))
}

const NUMBERS: usize = 1 + 3 * SHELLS;

fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut skins: ResMut<Assets<Lit<Sparks>>>,
    (live, device): (Res<Live>, Res<RenderDevice>),
) {
    let now = device.create_buffer(&BufferDescriptor {
        label: Some("fireworks"),
        size: (NUMBERS * size_of::<Vec4>()) as u64,
        usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    commands.spawn((
        Mesh3d(meshes.add(sparks())),
        MeshMaterial3d(skins.add(live.lit(Sparks { now }))),
        Transform::default(),
        // They bring their own mirror image.
        RenderLayers::layer(NOT_MIRRORED),
        NoFrustumCulling,
        NotShadowCaster,
    ));
}

fn draw(
    show: Res<Show>,
    drawn: Single<(&MeshMaterial3d<Lit<Sparks>>, &mut Visibility)>,
    (skins, queue): (Res<Assets<Lit<Sparks>>>, Res<RenderQueue>),
    mut water: Local<Vec4>,
    mut frames: Local<u32>,
) {
    // Drawn for the first moments in any case, so that the first one doesn't wait for a shader.
    *frames = frames.saturating_add(1);
    let (skin, mut visible) = drawn.into_inner();
    let on = show.on();
    visible.set_if_neq(if on || *frames < 120 {
        Visibility::Visible
    } else {
        Visibility::Hidden
    });
    let Some(skin) = skins.get(&skin.0).filter(|_| on) else {
        return;
    };
    if let Some(stage) = &show.stage {
        *water = stage.right.extend(stage.middle.y);
    }
    let mut now = [Vec4::ZERO; NUMBERS];
    now[0] = *water;
    for (shell, to) in show.shells.iter().zip(now[1..].as_chunks_mut::<3>().0) {
        if let Some(shell) = shell {
            to[0] = shell.at.extend(shell.age);
            to[1] = shell.colour.extend(shell.kind);
            to[2] = Vec4::new(shell.size, shell.seed, 1.0, 0.0);
        }
    }
    let bytes: Vec<u8> = (now.iter())
        .flat_map(|v| v.to_array())
        .flat_map(f32::to_le_bytes)
        .collect();
    queue.write_buffer(&skin.base.now, 0, &bytes);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_show_begins_and_ends_and_stays_over_the_water() {
        let road = Road::default();
        let stage = (0..road.len() as i64)
            .find_map(|mile| stage(&road, mile))
            .expect("a fjord");
        let ground = |p: Vec3| road.height(p.x, p.z);
        for aside in [-150.0, 0.0, 150.0] {
            let below = stage.middle + stage.right * aside;
            assert!(ground(below) < stage.middle.y, "they go up from the hill");
        }
        let mut show = Show {
            stage: Some(stage),
            ..default()
        };
        let (mut bursts, mut last, mut closest) = (0, -9.0, 9.0f32);
        for i in 0..(LONG + 10.0) as u32 * 60 {
            let t = i as f32 / 60.0;
            show.step(1.0 / 60.0, false, |at| {
                bursts += 1;
                closest = closest.min(t - last);
                last = t;
                assert!((95.0..165.0).contains(&(at.y - stage.middle.y)));
            });
        }
        println!("{bursts} bursts, never closer than {closest:.2} s");
        assert!((25..60).contains(&bursts));
        // Three a second is where it begins to be dangerous.
        assert!(closest > 0.6);
        assert!(show.stage.is_none() && !show.on(), "it goes on");
    }
}
