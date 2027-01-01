//! What only shines, such as sparks and lightning: it's added to the picture, and no light falls on
//! it. Bevy's own material can do that too, but its shader is twenty times as long, and writing it
//! took 25 to 35 ms.

use bevy::{
    asset::{RenderAssetUsages, embedded_asset},
    mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};

pub struct GlowPlugin;

impl Plugin for GlowPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "glow.wesl");
        app.add_plugins(MaterialPlugin::<Glow>::default());
    }
}

/// Times the colour of each corner. For a mesh from `shape`, in the world's own metres.
#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct Glow {
    #[uniform(0)]
    pub colour: LinearRgba,
}

/// All of these have the same layout, so they share one shader.
pub fn shape(positions: Vec<[f32; 3]>, colours: Vec<[f32; 4]>, corners: Vec<u32>) -> Mesh {
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
    .with_inserted_indices(Indices::U32(corners))
}

impl Material for Glow {
    fn vertex_shader() -> ShaderRef {
        "embedded://long_detour/glow.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://long_detour/glow.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Add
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
