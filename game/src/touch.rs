//! Thumbs on a touch screen. The page draws the controls and presses keys with them (`web/touch.js`);
//! only the steering comes from there as a number, because a key can't be half pressed.

#[cfg(target_arch = "wasm32")]
mod page {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = longDetourSteer)]
        pub fn steer() -> f32;
        #[wasm_bindgen(js_name = longDetourThumbs)]
        pub fn here() -> bool;
        #[wasm_bindgen(js_name = longDetourOffer)]
        pub fn offer(replay: bool);
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod page {
    pub fn steer() -> f32 {
        0.0
    }
    pub fn here() -> bool {
        false
    }
    pub fn offer(_: bool) {}
}

/// Whether somebody drives with their thumbs.
pub use page::here;
/// Shows the button that watches a crash again, or takes it away.
pub use page::offer;
/// -1 is all the way left, 1 all the way right, 0 also if there's no thumb.
pub use page::steer;
