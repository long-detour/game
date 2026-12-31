//! The pictures and models in `assets/`. In the browser they're files beside the game, so that a new
//! build costs a player only what changed: `web/beside.js` has fetched them before the game starts.
//! Everywhere else they're part of the program.

/// `asset!("sky.webp")` is what's in `game/assets/sky.webp`.
#[cfg(not(target_arch = "wasm32"))]
macro_rules! asset {
    ($name:expr) => {
        include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/", $name)).as_slice()
    };
}

#[cfg(target_arch = "wasm32")]
macro_rules! asset {
    ($name:expr) => {
        crate::beside::fetched($name)
    };
}

pub(crate) use asset;

/// It's kept for good, as it would be inside the program.
#[cfg(target_arch = "wasm32")]
pub fn fetched(name: &str) -> &'static [u8] {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = longDetourAsset)]
        fn asset(name: &str) -> Vec<u8>;
    }
    asset(name).leak()
}
