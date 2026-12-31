//! Broken glass that flies off, falls and stays on the road, and leaves that a car tears off a
//! bush, and drops out of a lake. Where each bit is follows from its
//! number and the time since it broke, in `shards.wesl`: after the throw it costs the processor
//! nothing.

use crate::{
    early::begins,
    look::{Lit, Live},
    world::TheRoad,
};
use bevy::{
    asset::{RenderAssetUsages, embedded_asset},
    camera::visibility::NoFrustumCulling,
    diagnostic::FrameCount,
    ecs::system::SystemParam,
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};
use car::Ground;

pub struct ShardsPlugin;

impl Plugin for ShardsPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "shards.wesl");
        app.add_plugins(MaterialPlugin::<Lit<Glass>>::default())
            .add_systems(Startup, spawn)
            .add_systems(
                Update,
                first.run_if(|frames: Res<FrameCount>| begins(&frames)),
            );
    }
}

/// So many lie on the road at once; the oldest goes when another breaks. Then the same for leaves.
const THROWS: usize = 8;
const LEAVES: usize = 8;
const DROPS: usize = 8;
const BITS: u32 = 45;

/// What the shader hears; it's described there.
#[derive(Clone, Default, ShaderType)]
struct Thrown {
    from: Vec4,
    going: Vec4,
    up: Vec4,
    floor: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct Glass {
    #[uniform(0)]
    thrown: Thrown,
}

impl Material for Glass {
    fn vertex_shader() -> ShaderRef {
        "embedded://long_detour/dents/shards.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://long_detour/dents/shards.wesl".into()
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

/// The throws that lie on the road, or are ready to be used.
#[derive(Resource)]
struct Lying {
    all: Vec<(Handle<Lit<Glass>>, Entity)>,
    next: usize,
    leaf: usize,
    drop: usize,
}

fn spawn(
    mut commands: Commands,
    live: Res<Live>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut glasses: ResMut<Assets<Lit<Glass>>>,
) {
    let mesh = meshes.add(bits());
    let all = (0..THROWS + LEAVES + DROPS)
        .map(|_| {
            let glass = glasses.add(live.lit(Glass {
                thrown: Thrown::default(),
            }));
            let entity = commands
                .spawn((
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(glass.clone()),
                    Visibility::Hidden,
                    (NoFrustumCulling, NotShadowCaster, NotShadowReceiver),
                ))
                .id();
            (glass, entity)
        })
        .collect();
    commands.insert_resource(Lying {
        all,
        next: 0,
        leaf: 0,
        drop: 0,
    });
}

/// Triangles that all lie in one spot. Each bit has six random numbers and knows its corners.
fn bits() -> Mesh {
    let chance = |i: u32, k: u32| {
        let mut h = i.wrapping_mul(0x9E37_79B1) ^ (k + 31).wrapping_mul(0x85EB_CA77);
        h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
        h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
        ((h ^ (h >> 15)) >> 8) as f32 / 16_777_215.0
    };
    let numbers = |first: u32| -> Vec<[f32; 3]> {
        (0..BITS)
            .flat_map(|i| [[0, 1, 2].map(|k| chance(i, first + k)); 3])
            .collect()
    };
    let corners: Vec<[f32; 2]> = (0..BITS)
        .flat_map(|i| [0.0, 1.0, 2.0].map(|k| [k, chance(i, 9)]))
        .collect();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, numbers(0))
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, numbers(3))
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, corners)
    .with_inserted_indices(Indices::U32((0..BITS * 3).collect()))
}

/// The first is drawn early, empty: its shader is ready when glass breaks.
fn first(lying: Res<Lying>, mut seen: Query<&mut Visibility>) {
    if let Ok(mut seen) = seen.get_mut(lying.all[0].1) {
        *seen = Visibility::Visible;
    }
}

#[derive(SystemParam)]
pub struct Shards<'w, 's> {
    time: Res<'w, Time>,
    road: Res<'w, TheRoad>,
    lying: ResMut<'w, Lying>,
    glasses: ResMut<'w, Assets<Lit<Glass>>>,
    seen: Query<'w, 's, &'static mut Visibility>,
}

impl Shards<'_, '_> {
    /// A lamp's glass breaks at `from`, moving at `going`.
    pub fn throw(&mut self, from: Vec3, going: Vec3, red: bool) {
        let place = self.lying.next;
        self.lying.next = (place + 1) % THROWS;
        // It comes down about here: the road is flat enough around it.
        let lands = from + going.with_y(0.0) * 0.4;
        self.send(place, from, going.extend(f32::from(u8::from(red))), lands);
    }

    /// Leaves come off a bush around `from`. The air stops them soon.
    pub fn leaves(&mut self, from: Vec3, going: Vec3) {
        let place = self.lying.leaf;
        self.lying.leaf = (place + 1) % LEAVES;
        let lands = from + going.with_y(0.0) * 0.35;
        self.send(THROWS + place, from, going.extend(2.0), lands);
    }

    /// Water flies up from `from` and falls back into the lake, which stands at `level`.
    pub fn drops(&mut self, from: Vec3, going: Vec3, level: f32) {
        let place = self.lying.drop;
        self.lying.drop = (place + 1) % DROPS;
        let onto = (from.with_y(level), Vec3::Y);
        self.fly(THROWS + LEAVES + place, from, going.extend(3.0), onto);
    }

    fn send(&mut self, place: usize, from: Vec3, going: Vec4, lands: Vec3) {
        let ground = self.road.at(lands.x, lands.z);
        let onto = (lands.with_y(ground.height), ground.normal);
        self.fly(place, from, going, onto);
    }

    /// `onto`: a point of the ground it comes down on, and that ground's normal.
    fn fly(&mut self, place: usize, from: Vec3, going: Vec4, onto: (Vec3, Vec3)) {
        let (glass, entity) = &self.lying.all[place];
        if let Some(mut glass) = self.glasses.get_mut(glass) {
            glass.base.thrown = Thrown {
                from: from.extend(self.time.elapsed_secs_wrapped()),
                going,
                up: onto.1.extend(1.0),
                floor: onto.0.extend(place as f32),
            };
        }
        if let Ok(mut seen) = self.seen.get_mut(*entity) {
            *seen = Visibility::Visible;
        }
    }
}
