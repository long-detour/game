//! `?cam=x,y,z,yaw,pitch` in the page's address: the camera stands there and looks that way, in
//! metres and degrees, as `--cam` has it for a picture. With `?at=`, so that the road is there.

use crate::camera::{Fixed, MainCamera};
use bevy::prelude::*;

pub struct StandPlugin;

impl Plugin for StandPlugin {
    fn build(&self, app: &mut App) {
        let Some(place) = page::cam().as_deref().and_then(placed) else {
            return;
        };
        app.add_systems(
            PostStartup,
            move |mut commands: Commands, camera: Single<Entity, With<MainCamera>>| {
                commands.entity(*camera).insert((place, Fixed));
            },
        );
    }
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
    }
    pub fn cam() -> Option<Vec<f32>> {
        Some(long_detour_cam())
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod page {
    pub fn cam() -> Option<Vec<f32>> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
