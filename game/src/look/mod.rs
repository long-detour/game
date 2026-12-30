//! How everything looks: `sky.rs` the light, `ground.rs` the road, the land and the water,
//! `plants.rs` what grows. They share `light.wesl`, so near and far agree on sun and haze.

mod ground;
mod photo;
mod plants;
mod sky;

pub use sky::sun_direction;

use bevy::{prelude::*, shader::load_shader_library};

pub struct LookPlugin;

impl Plugin for LookPlugin {
    fn build(&self, app: &mut App) {
        load_shader_library!(app, "light.wesl");
        app.add_plugins((sky::SkyPlugin, ground::GroundPlugin, plants::PlantsPlugin));
    }
}
