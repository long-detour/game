//! The time between two frames, as the browser shows them. Bevy reads the clock when it's done with
//! the frame before, and how long that took is different every time. A step that's a few milliseconds
//! too long and then one too short make the road jerk, although every frame comes on time.
//!
//! `?try=owntime` leaves it to Bevy, and `?smooth` says how evenly the car moves.

use bevy::prelude::*;

pub struct ClockPlugin;

#[cfg(not(target_arch = "wasm32"))]
impl Plugin for ClockPlugin {
    fn build(&self, _: &mut App) {}
}

#[cfg(target_arch = "wasm32")]
impl Plugin for ClockPlugin {
    fn build(&self, app: &mut App) {
        if !crate::look::leaves_out("owntime") {
            app.add_systems(First, tick.before(bevy::time::TimeSystems));
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn tick(mut strategy: ResMut<bevy::time::TimeUpdateStrategy>, mut before: Local<Option<f64>>) {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        /// When the browser began this frame, ms: `web/pipelines.js`.
        #[wasm_bindgen(js_name = longDetourFrame)]
        fn long_detour_frame() -> f64;
    }
    let now = long_detour_frame();
    // Never nothing at all: some of what moves divides by it.
    let gone = (now - before.unwrap_or(now)).max(0.01);
    *before = Some(now);
    *strategy = bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f64(
        gone / 1000.0,
    ));
}
