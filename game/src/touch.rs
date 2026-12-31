//! Thumbs on a touch screen. The page draws the controls and presses keys with them (`web/touch.js`);
//! only what a key can't do comes from there as a number: to steer or walk a little, and to look.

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
        #[wasm_bindgen(js_name = longDetourAhead)]
        pub fn ahead() -> f32;
        #[wasm_bindgen(js_name = longDetourLookLeft)]
        pub fn look_left() -> f32;
        #[wasm_bindgen(js_name = longDetourLookUp)]
        pub fn look_up() -> f32;
        #[wasm_bindgen(js_name = longDetourAfoot)]
        pub fn afoot(place: u32, door: u32);
        #[wasm_bindgen(js_name = longDetourPhoto)]
        pub fn photo(on: bool);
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
    pub fn ahead() -> f32 {
        0.0
    }
    pub fn look_left() -> f32 {
        0.0
    }
    pub fn look_up() -> f32 {
        0.0
    }
    pub fn afoot(_: u32, _: u32) {}
    pub fn photo(_: bool) {}
}

/// Where you are: 0 in the car, 1 on foot, 2 in the boat. And what the button for F says: 0 there's
/// none, 1 get in, 2 get out.
pub use page::afoot;
/// On foot: 1 is straight ahead, -1 back, more than 1 is running.
pub use page::ahead;
/// Whether somebody drives with their thumbs.
pub use page::here;
/// Shows the button that watches a crash again, or takes it away.
pub use page::offer;
/// Photo mode has other buttons, and the whole screen to look round with.
pub use page::photo;
/// -1 is all the way left, 1 all the way right, 0 also if there's no thumb.
pub use page::steer;
/// How far the thumb has turned your head since this was last asked, radians.
pub use page::{look_left, look_up};
