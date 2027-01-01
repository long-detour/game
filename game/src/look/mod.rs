//! How everything looks: `sky.rs` the light, `ground.rs` the road, the land and the water,
//! `plants.rs` what grows. They share `light.wesl`, so near and far agree on sun and haze.

mod bend;
mod blades;
mod casters;
mod far_map;
mod fireflies;
mod glass;
mod ground;
mod lie;
mod made;
mod mirror;
pub mod photo;
mod picture;
mod plants;
mod scans;
mod sky;
mod slab;
mod surroundings;
mod verge;
mod weather;

pub use bend::{Bends, CarMaterial, Part, tag as bent_tag};
pub use glass::{Cracks, GlassMaterial};
pub use mirror::NOT_MIRRORED;
pub use sky::{ONLY_SHADOWS, sun_direction};
pub use weather::{Lit, Live, Weather, WeatherSet};

use bevy::{prelude::*, shader::load_shader_library};
use std::sync::atomic::Ordering;

pub struct LookPlugin;

impl Plugin for LookPlugin {
    fn build(&self, app: &mut App) {
        load_shader_library!(app, "light.wesl");
        // `?try=solidfirst`: everything solid, then leaves and grass; `leavesfirst`: the other way round.
        let order = u8::from(leaves_out("solidfirst")) + 2 * u8::from(leaves_out("leavesfirst"));
        bevy::core_pipeline::core_3d::CUTOUTS.store(order, Ordering::Relaxed);
        app.add_plugins((
            weather::WeatherPlugin,
            sky::SkyPlugin,
            (casters::CastersPlugin, far_map::FarMapPlugin),
            ground::GroundPlugin,
            (plants::PlantsPlugin, blades::BladesPlugin),
            (scans::ScansPlugin, verge::VergePlugin, made::MadePlugin),
            fireflies::FirefliesPlugin,
            bend::BendPlugin,
            glass::GlassPlugin,
            (mirror::MirrorPlugin, surroundings::SurroundingsPlugin),
            picture::PicturePlugin,
        ));
        #[cfg(not(target_arch = "wasm32"))]
        from_disk(app);
    }
}

/// With `LONG_DETOUR_SHADERS=game/src/look` the shaders come from there, so that trying a change to
/// one needs no build.
#[cfg(not(target_arch = "wasm32"))]
fn from_disk(app: &mut App) {
    use bevy::asset::io::embedded::EmbeddedAssetRegistry;
    let Ok(folder) = std::env::var("LONG_DETOUR_SHADERS") else {
        return;
    };
    let files = std::fs::read_dir(&folder).expect("LONG_DETOUR_SHADERS is a folder");
    for path in files.flatten().map(|file| file.path()) {
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if name.ends_with(".wesl") {
            let text = std::fs::read(&path).expect("a shader can be read");
            let place = format!("long_detour/look/{name}");
            let world = app.world();
            world.resource::<EmbeddedAssetRegistry>().insert_asset(
                path.clone(),
                place.as_ref(),
                text,
            );
            // One of them may have been read already.
            world
                .resource::<AssetServer>()
                .reload(format!("embedded://{place}"));
        }
    }
}

/// Whether `?try=` in the page's address (or `LONG_DETOUR_TRY`, without a page) has this word, for
/// measuring what a part of the picture costs: `nopicture`, `noshafts`, `nobloom`, `nomsaa`, `noshadow`,
/// `map2048` (a smaller shadow map), `near35` (full trees less far), `branches0` (only their far pictures), `branches2` (full trees twice as far), `nograss`, `noblades` (only its photographed tufts), and in the storm
/// `norain`, `nosplash`, `nospray`, `nocloud` (our materials see no storm clouds) and `nowet` (nor
/// a wet road). `fireworks` has them at once by the fjord, `boat` starts in the rowing boat. `ghost` adds one: a ghost right ahead all the time.
#[cfg(target_arch = "wasm32")]
pub fn leaves_out(word: &str) -> bool {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = longDetourTry)]
        fn long_detour_try(word: &str) -> bool;
    }
    long_detour_try(word)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn leaves_out(word: &str) -> bool {
    std::env::var("LONG_DETOUR_TRY").is_ok_and(|words| words.split(',').any(|w| w == word))
}
