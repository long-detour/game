//! The game's part in the title screen and the menu. The page draws them (`web/front.js`) and says in
//! every frame where the player is. Here the car waits, the camera glides round it, the light becomes
//! what was chosen, and time stands still for whoever stops on the way.

mod glide;

use crate::{
    camera::{CameraSet, follow},
    look::Weather,
};
use bevy::{input::InputSystems, prelude::*};
use glide::Glide;

pub struct FrontPlugin;

impl Plugin for FrontPlugin {
    fn build(&self, app: &mut App) {
        let front = page::front();
        app.insert_resource(front)
            .insert_resource(Glide::new(front == Front::Title))
            .init_resource::<Light>()
            .add_systems(First, listen)
            .add_systems(PreUpdate, stand_still.after(InputSystems))
            .add_systems(Update, glide::glide.in_set(CameraSet).after(follow))
            .add_systems(PostUpdate, glide::light.before(TransformSystems::Propagate));
    }
}

/// Where the player is.
#[derive(Resource, Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum Front {
    /// Out on the road, in the car or not.
    #[default]
    Driving,
    /// The game has just opened: the car waits at the start of the road.
    Title,
    /// In the menu, on the way.
    Stopped,
}

/// Seconds the car has, to settle on its springs before it waits.
const SETTLES: f32 = 1.5;

/// Whether the cars move. In the title nobody does, and nobody hoots at you for standing there.
pub fn rolls(front: Res<Front>, time: Res<Time>) -> bool {
    *front != Front::Title || time.elapsed_secs() < SETTLES
}

/// What the light is for the whole drive, if somebody has chosen that. Otherwise the road says, mile
/// by mile. The storm on the pass comes either way.
#[derive(Resource, Default)]
pub struct Light {
    chosen: Option<Weather>,
    /// On its way to what's chosen, and how much of it there is: 0 is all the road's own.
    now: Weather,
    share: f32,
}

impl Light {
    /// How far the night has come, where the road would have it at `road`.
    pub fn night(&self, road: f32) -> f32 {
        self.chosen.map_or(road, |light| light.night)
    }

    /// Cloud and wet, where the road would have these.
    pub fn day(&self, cloud: f32, wet: f32) -> (f32, f32) {
        let mix = |road: f32, chosen: f32| road + (chosen - road) * self.share;
        (mix(cloud, self.now.cloud), mix(wet, self.now.wet))
    }

    /// How dull the day is. The road never has one of these by itself.
    pub fn dull(&self) -> f32 {
        self.now.dull * self.share
    }

    /// Clouds and puddles take half a second, not a frame.
    fn step(&mut self, dt: f32) {
        let goal = f32::from(u8::from(self.chosen.is_some()));
        if let Some(chosen) = self.chosen {
            let ease = if self.share == 0.0 {
                1.0
            } else {
                1.0 - (-dt / 0.25).exp()
            };
            self.now.cloud += (chosen.cloud - self.now.cloud) * ease;
            self.now.wet += (chosen.wet - self.now.wet) * ease;
            self.now.dull += (chosen.dull - self.now.dull) * ease;
        }
        self.share += (goal - self.share).clamp(-dt / 0.5, dt / 0.5);
    }
}

fn listen(mut front: ResMut<Front>, mut light: ResMut<Light>, time: Res<Time<Real>>) {
    front.set_if_neq(page::front());
    let chosen = page::light();
    // Whoever looks at `is_changed` wants to know of a choice, not of every frame.
    if light.chosen != chosen {
        light.chosen = chosen;
    }
    light
        .bypass_change_detection()
        .step(time.delta_secs().min(0.1));
}

/// In the menu a gamepad is the menu's, and time stops for whoever was on the way. The keyboard is
/// the menu's already: the browser sees to that.
fn stand_still(
    front: Res<Front>,
    mut time: ResMut<Time<Virtual>>,
    mut pads: Query<&mut Gamepad>,
    mut stopped: Local<bool>,
) {
    if *front != Front::Driving {
        for mut pad in &mut pads {
            pad.digital_mut().reset_all();
            *pad.analog_mut() = default();
        }
    }
    if *front == Front::Stopped {
        // Photo mode may have stopped it before, and then it stays so afterwards.
        if !time.is_paused() {
            time.pause();
            *stopped = true;
        }
    } else if *stopped {
        time.unpause();
        *stopped = false;
    }
}

#[cfg(target_arch = "wasm32")]
mod page {
    use super::{Front, Weather};
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = longDetourFront)]
        fn long_detour_front() -> u32;
        #[wasm_bindgen(js_name = longDetourLight)]
        fn long_detour_light(which: u32) -> f32;
        /// Whether the car is being looked at, from all sides.
        #[wasm_bindgen(js_name = longDetourShows)]
        pub fn shows() -> bool;
        /// How far it was turned by hand since this was last asked, radians.
        #[wasm_bindgen(js_name = longDetourTurned)]
        pub fn turned() -> f32;
        /// The player has asked for less motion.
        #[wasm_bindgen(js_name = longDetourCalm)]
        pub fn calm() -> bool;
    }
    pub fn front() -> Front {
        match long_detour_front() {
            1 => Front::Title,
            2 => Front::Stopped,
            _ => Front::Driving,
        }
    }
    /// The list is in `web/screens.js`. No number means that nothing was chosen.
    pub fn light() -> Option<Weather> {
        let [night, cloud, wet, dull] = [0, 1, 2, 3].map(long_detour_light);
        night.is_finite().then_some(Weather {
            night,
            cloud,
            wet,
            flash: 0.0,
            // Most of them don't say.
            dull: if dull.is_finite() { dull } else { 0.0 },
        })
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod page {
    use super::{Front, Weather};
    pub fn front() -> Front {
        Front::Driving
    }
    pub fn light() -> Option<Weather> {
        None
    }
    pub fn shows() -> bool {
        false
    }
    pub fn turned() -> f32 {
        0.0
    }
    pub fn calm() -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dull_day_comes_softly_and_goes_again() {
        let mut light = Light::default();
        assert!(light.dull() <= 0.0);
        let dull = crate::look::Always::grey(1.0).weather;
        for (chosen, goal) in [(Some(dull), 1.0), (None, 0.0)] {
            light.chosen = chosen;
            let mut before = light.dull();
            for _ in 0..60 {
                light.step(0.016);
                assert!((light.dull() - before).abs() < 0.05);
                before = light.dull();
            }
            assert!((before - goal).abs() < 0.01);
        }
    }

    #[test]
    fn the_road_has_its_own_light_until_somebody_chooses() {
        let mut light = Light::default();
        light.step(0.016);
        assert_eq!((light.night(0.7), light.day(0.3, 0.9)), (0.7, (0.3, 0.9)));
        light.chosen = Some(Weather {
            night: 1.0,
            cloud: 0.1,
            wet: 0.6,
            flash: 0.0,
            dull: 0.0,
        });
        // Softly: no frame changes it much, and after a second it's there.
        let mut before = light.day(0.3, 0.9);
        for _ in 0..60 {
            light.step(0.016);
            let now = light.day(0.3, 0.9);
            assert!((now.0 - before.0).abs() < 0.05 && (now.1 - before.1).abs() < 0.05);
            before = now;
        }
        assert!((before.0 - 0.1).abs() < 0.01 && (before.1 - 0.6).abs() < 0.01);
        assert_eq!(light.night(0.0), 1.0);
        light.chosen = None;
        for _ in 0..60 {
            light.step(0.016);
        }
        assert_eq!((light.night(0.7), light.day(0.3, 0.9)), (0.7, (0.3, 0.9)));
    }
}
