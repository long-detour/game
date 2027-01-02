//! `?cam=x,y,z,yaw,pitch` in the page's address: the camera stands there and looks that way, in
//! metres and degrees, as `--cam` has it for a picture. With `?at=`, so that the road is there. And
//! with `&try=beside` they count from the car, and the camera goes along with it.
//!
//! `?still=8`: after eight seconds the game stands still, and every frame until then is a sixtieth of
//! a second, however long it took. So two builds can be photographed at the same moment, with the same
//! clouds, wind and rain, and `tools/same.py` can say what differs.

use crate::{
    camera::{Fixed, MainCamera},
    night::OnCar,
};
use bevy::prelude::*;
use bevy::time::{TimeSystems, TimeUpdateStrategy, Virtual};
use std::time::Duration;

pub struct StandPlugin;

impl Plugin for StandPlugin {
    fn build(&self, app: &mut App) {
        if let Some(moment) = page::still().filter(|s| s.is_finite()) {
            still_at(app, moment);
        }
        let Some(place) = page::cam().as_deref().and_then(placed) else {
            return;
        };
        let beside = crate::look::leaves_out("beside");
        app.add_systems(
            PostStartup,
            move |mut commands: Commands, camera: Single<Entity, With<MainCamera>>| {
                let mut camera = commands.entity(*camera);
                camera.insert((place, Fixed));
                if beside {
                    camera.insert(OnCar(place));
                }
            },
        );
    }
}

/// Even steps up to that second, and then none.
fn still_at(app: &mut App, moment: f32) {
    let step = Duration::from_secs_f64(1.0 / 60.0);
    app.insert_resource(TimeUpdateStrategy::ManualDuration(step));
    app.add_systems(
        First,
        (move |mut time: ResMut<Time<Virtual>>| {
            if time.elapsed_secs() >= moment && !time.is_paused() {
                time.pause();
            }
        })
        .before(TimeSystems),
    );
}

/// Where that is, if they're five numbers that make sense.
pub fn placed(numbers: &[f32]) -> Option<Transform> {
    let &[x, y, z, yaw, pitch] = numbers else {
        return None;
    };
    let turn = Quat::from_euler(EulerRot::YXZ, yaw.to_radians(), pitch.to_radians(), 0.0);
    (numbers.iter().all(|n| n.is_finite()))
        .then(|| Transform::from_xyz(x, y, z).with_rotation(turn))
}

#[cfg(target_arch = "wasm32")]
mod page {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = longDetourCam)]
        fn long_detour_cam() -> Vec<f32>;
        #[wasm_bindgen(js_name = longDetourStill)]
        fn long_detour_still() -> f32;
    }
    pub fn cam() -> Option<Vec<f32>> {
        Some(long_detour_cam())
    }
    /// NaN without `?still`.
    pub fn still() -> Option<f32> {
        Some(long_detour_still())
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod page {
    pub fn cam() -> Option<Vec<f32>> {
        None
    }
    pub fn still() -> Option<f32> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_stands_still_at_the_second_asked_for() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        still_at(&mut app, 0.5);
        for _ in 0..90 {
            app.update();
        }
        let gone = app.world().resource::<Time<Virtual>>().elapsed_secs();
        assert!((0.5..0.52).contains(&gone), "{gone} s");
    }

    #[test]
    fn it_looks_the_way_the_numbers_say() {
        let ahead = placed(&[1.0, 2.0, 3.0, 0.0, 0.0]).unwrap();
        assert_eq!(ahead.translation, Vec3::new(1.0, 2.0, 3.0));
        assert!(ahead.forward().distance(Vec3::NEG_Z) < 1e-5);
        let left = placed(&[0.0, 0.0, 0.0, 90.0, 0.0]).unwrap();
        assert!(left.forward().distance(Vec3::NEG_X) < 1e-5);
        assert!(placed(&[]).is_none() && placed(&[f32::NAN; 5]).is_none());
    }
}
