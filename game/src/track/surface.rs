//! What the race track's buildings are made of: photographs of concrete and metal, painted in any
//! colour, and boards, wire and lamps. One material for all, so a stretch of them is one draw.

use crate::{
    beside::asset,
    look::{Lit, Live, photo},
};
use bevy::{
    asset::embedded_asset,
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, Face, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};

/// In the order of the pictures, as built.wesl has them too.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Stuff {
    #[default]
    Concrete,
    /// Smooth painted metal, and the steel of the rails.
    Sheet,
    /// Metal with ribs that run away from the road, or up a wall.
    Ribs,
    /// Slats, one above the other.
    Shutter,
    /// One of the eight boards: these, and the next four.
    Board,
    Net = 6,
    /// The three waves of a guard rail.
    Rail,
    /// From here on models bring their own places in their own pictures.
    Lorry,
    Motorhome,
    Props,
    Wood,
    /// It shines by itself.
    Lamp,
    Glass,
}

impl Stuff {
    /// Its picture is laid on by the metre, and not once over the whole face.
    pub fn repeats(self) -> bool {
        !matches!(
            self,
            Self::Board | Self::Lorry | Self::Motorhome | Self::Props | Self::Wood
        )
    }

    /// How many metres its picture shows.
    pub fn metres(self) -> f32 {
        match self {
            Self::Concrete => 2.7,
            Self::Sheet => 2.5,
            Self::Net => 1.0,
            _ => 2.0,
        }
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
#[bind_group_data(Open)]
pub struct Built {
    #[texture(0, dimension = "2d_array")]
    #[sampler(1)]
    photo: Handle<Image>,
    #[texture(2, dimension = "2d_array")]
    bumps: Handle<Image>,
    /// It's wire, which one looks through.
    open: bool,
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Open(bool);

impl From<&Built> for Open {
    fn from(built: &Built) -> Self {
        Self(built.open)
    }
}

impl Material for Built {
    fn vertex_shader() -> ShaderRef {
        "embedded://long_detour/track/built.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://long_detour/track/built.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        if self.open {
            AlphaMode::AlphaToCoverage
        } else {
            AlphaMode::Opaque
        }
    }
    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let open = key.bind_group_data.0;
        descriptor.primitive.cull_mode = (!open).then_some(Face::Back);
        Ok(())
    }
}

pub struct SurfacePlugin;

impl Plugin for SurfacePlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "built.wesl");
        app.add_plugins(MaterialPlugin::<Lit<Built>>::default())
            .add_systems(Startup, load);
    }
}

/// What's solid, and what one looks through.
#[derive(Resource)]
pub struct Surfaces {
    pub solid: Handle<Lit<Built>>,
    pub open: Handle<Lit<Built>>,
}

macro_rules! pictures {
    ($end:literal: $($name:literal)*) => {
        [$(asset!(concat!("track/", $name, $end))),*]
    };
}

fn load(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut surfaces: ResMut<Assets<Lit<Built>>>,
    live: Res<Live>,
) {
    let photo = images.add(photo::layers(&pictures!(".webp": "concrete" "sheet" "ribs" "shutter" "boards0" "boards1" "net" "rail" "truck" "motorhome" "props" "wood"), true, false));
    let bumps = images.add(photo::layers(&pictures!("_n.webp": "concrete" "sheet" "ribs" "shutter" "boards0" "boards1" "net" "rail" "smooth" "smooth" "smooth" "smooth"), false, false));
    let mut surface = |open| {
        let (photo, bumps) = (photo.clone(), bumps.clone());
        surfaces.add(live.lit(Built { photo, bumps, open }))
    };
    let (solid, open) = (surface(false), surface(true));
    commands.insert_resource(Surfaces { solid, open });
}
