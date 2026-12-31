//! The windows of cars. They bend with the rest, and crack: `glass.wesl` works out how badly from
//! what each car sends already, so a crack costs nothing until there is one.

use super::Bends;
use bevy::{
    asset::embedded_asset,
    ecs::system::SystemParamItem,
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::{
        render_resource::{
            AsBindGroup, AsBindGroupError, BindGroupBuilder, BindGroupLayout, BindGroupLayoutEntry,
        },
        renderer::RenderDevice,
    },
    shader::ShaderRef,
};

pub type GlassMaterial = ExtendedMaterial<StandardMaterial, Cracks>;

#[derive(Asset, TypePath, Clone)]
pub struct Cracks(Bends);

pub struct GlassPlugin;

impl Plugin for GlassPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "glass.wesl");
        app.add_plugins(MaterialPlugin::<GlassMaterial>::default());
    }
}

impl Cracks {
    pub fn on(bends: &Bends, base: StandardMaterial) -> GlassMaterial {
        ExtendedMaterial {
            base,
            extension: Self(bends.clone()),
        }
    }
}

impl MaterialExtension for Cracks {
    fn vertex_shader() -> ShaderRef {
        "embedded://long_detour/look/glass.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://long_detour/look/glass.wesl".into()
    }
}

/// The same buffer as for the metal.
impl AsBindGroup for Cracks {
    type Data = ();
    type Param = ();

    fn label() -> &'static str {
        "cracks"
    }

    fn bind_group_data(&self) {}

    fn build_bind_group(
        &self,
        layout: &BindGroupLayout,
        device: &RenderDevice,
        param: &mut SystemParamItem<'_, '_, ()>,
        bindless: bool,
        output: &mut BindGroupBuilder,
    ) -> Result<(), AsBindGroupError> {
        self.0
            .build_bind_group(layout, device, param, bindless, output)
    }

    fn bind_group_layout_entries(
        device: &RenderDevice,
        bindless: bool,
    ) -> Vec<BindGroupLayoutEntry> {
        Bends::bind_group_layout_entries(device, bindless)
    }
}
