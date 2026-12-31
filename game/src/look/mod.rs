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
        app.insert_resource(Weather {
            night: 1.0,
            ..default()
        });
        load_shader_library!(app, "light.wesl");
        app.add_plugins((sky::SkyPlugin, ground::GroundPlugin, plants::PlantsPlugin));
    }
}

/// Whether `?try=` in the page's address (or `LONG_ROAD_TRY`, without a page) has this word, for
/// measuring what a part of the picture costs: `noshafts`, `nobloom`, `nomsaa`, `noshadow`,
/// `map2048` (a smaller shadow map), `near35` (full trees less far) and `nograss`.
#[cfg(target_arch = "wasm32")]
fn leaves_out(word: &str) -> bool {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = longRoadTry)]
        fn long_road_try(word: &str) -> bool;
    }
    long_road_try(word)
}

#[cfg(not(target_arch = "wasm32"))]
fn leaves_out(word: &str) -> bool {
    std::env::var("LONG_ROAD_TRY").is_ok_and(|words| words.split(',').any(|w| w == word))
}

// STAND-IN
#[derive(Resource, Default)]
pub struct Weather {
    pub night: f32,
    pub cloud: f32,
    pub wet: f32,
    pub flash: f32,
}
