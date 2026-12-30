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
        let no = std::env::var("NO").unwrap_or_default();
        if !no.contains("sky") {
            app.add_plugins(sky::SkyPlugin);
        }
        if !no.contains("ground") {
            app.add_plugins(ground::GroundPlugin);
        }
        if !no.contains("plants") {
            app.add_plugins(plants::PlantsPlugin);
        }
    }
}
