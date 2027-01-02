//! What the page asks for.

use robot::crash::Kind;

/// What the page's address asks for, for measuring: where to begin (`?at=790`, metres along the
/// road), whether the car drives itself (`?auto`), and what it runs into (`?crash=tree`).
#[cfg(target_arch = "wasm32")]
pub fn asked() -> (Option<f32>, bool, Option<Kind>) {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = longDetourStart)]
        fn long_detour_start() -> f32;
        #[wasm_bindgen(js_name = longDetourAuto)]
        fn long_detour_auto() -> bool;
        #[wasm_bindgen(js_name = longDetourCrash)]
        fn long_detour_crash() -> String;
    }
    let at = long_detour_start();
    let at = (at.is_finite() && at.abs() < 20_000.0).then_some(at);
    (at, long_detour_auto(), Kind::named(&long_detour_crash()))
}

#[cfg(not(target_arch = "wasm32"))]
pub fn asked() -> (Option<f32>, bool, Option<Kind>) {
    (None, false, None)
}
