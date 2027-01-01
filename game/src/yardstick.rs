//! `?yardstick=83` in the page's address, `--yardstick 83` for a picture: the same road for ever,
//! straight and flat, wet under a grey sky, between two plain rows of walls, and the car goes exactly
//! so many km/h. Nobody meets it on the trip. It's for holding the picture at speed beside another
//! game's on a race track: spray, blur, the grain of the road, and what a frame costs without a forest.

use crate::{
    drive::Drive,
    look::{Always, Weather},
    shot::Shot,
    traffic::Others,
    world::TheRoad,
};
use bevy::prelude::*;
use road::{Road, miles};

pub struct YardstickPlugin;

/// It's on, and the car goes this fast, m/s.
#[derive(Resource, Clone, Copy)]
pub struct Yardstick(f32);

impl Yardstick {
    pub const ALWAYS: Always = Always {
        weather: Self::WEATHER,
        rain: Self::RAIN,
    };
    /// Enough for rings in the puddles, and too little for thunder.
    const RAIN: f32 = 0.3;
    /// Dull midday without a sun, and the road soaked.
    const WEATHER: Weather = Weather {
        night: 0.0,
        cloud: 1.0,
        wet: 1.0,
        flash: 0.0,
        dull: 1.0,
    };

    fn at(km_h: f32) -> Option<Self> {
        (0.0..=400.0).contains(&km_h).then_some(Self(km_h / 3.6))
    }
}

impl Plugin for YardstickPlugin {
    fn build(&self, app: &mut App) {
        let shot = app.world().get_resource::<Shot>();
        let asked = shot.map_or_else(page::yardstick, |shot| shot.yardstick);
        let Some(yardstick) = asked.and_then(Yardstick::at) else {
            return;
        };
        // Before anything looks at the road.
        app.insert_resource(TheRoad(Road::new(vec![miles::yardstick()])))
            .insert_resource(yardstick)
            .insert_resource(Yardstick::ALWAYS)
            .add_systems(Startup, build)
            .add_systems(PostStartup, set_off);
    }
}

fn set_off(yardstick: Res<Yardstick>, mut drive: ResMut<Drive>, mut others: ResMut<Others>) {
    let speed = yardstick.0;
    drive.driver.autopilot = true;
    drive.driver.holds = Some(speed);
    drive.car.vel = drive.car.forward() * speed;
    for wheel in &mut drive.car.wheels {
        wheel.spin = speed / car::WHEEL_RADIUS;
    }
    // Nobody in the way. They stay where they are, far behind: see `Drive::step`.
    for other in &mut others.0.others {
        other.car.pos.z += 9000.0;
        other.before = other.car;
    }
}

/// From one pillar to the next, and how far the walls go: over a minute at 160 km/h. Metres.
const BAY: f32 = 8.0;
const LONG: f32 = 3200.0;

/// Left a stand on pillars behind a low wall, right a row of garages.
fn build(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut paint = |shade: f32| {
        materials.add(StandardMaterial {
            base_color: Color::linear_rgb(shade, shade, shade * 1.05),
            perceptual_roughness: 0.8,
            ..default()
        })
    };
    let (pale, grey, dark) = (paint(0.45), paint(0.16), paint(0.025));
    let parts = [
        // How large, where (right, up), how far along the bay, and its paint.
        (Vec3::new(0.25, 1.1, BAY), Vec3::new(-9.0, 0.45, 0.0), &pale),
        (Vec3::new(0.5, 9.0, 0.5), Vec3::new(-14.0, 4.5, 0.0), &dark),
        (Vec3::new(9.0, 0.5, BAY), Vec3::new(-18.0, 9.2, 0.0), &grey),
        (Vec3::new(6.0, 3.0, BAY), Vec3::new(-20.0, 1.5, 0.0), &grey),
        (Vec3::new(0.25, 1.1, BAY), Vec3::new(9.0, 0.45, 0.0), &pale),
        (Vec3::new(6.0, 6.0, BAY), Vec3::new(17.0, 3.0, 0.0), &grey),
        (Vec3::new(0.2, 3.0, 5.0), Vec3::new(13.95, 1.6, 0.0), &dark),
        (Vec3::new(0.3, 0.6, BAY), Vec3::new(13.9, 5.2, 0.0), &pale),
    ];
    for (size, at, paint) in parts {
        let mesh = meshes.add(Cuboid::from_size(size));
        commands.spawn_batch(
            (-5..(LONG / BAY) as i32)
                .map(|bay| {
                    (
                        Mesh3d(mesh.clone()),
                        MeshMaterial3d(paint.clone()),
                        Transform::from_translation(at - Vec3::Z * bay as f32 * BAY),
                    )
                })
                .collect::<Vec<_>>(),
        );
    }
}

#[cfg(target_arch = "wasm32")]
mod page {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = longDetourYardstick)]
        fn long_detour_yardstick() -> f32;
    }
    /// NaN without `?yardstick`.
    pub fn yardstick() -> Option<f32> {
        Some(long_detour_yardstick())
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod page {
    pub fn yardstick() -> Option<f32> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_straight_and_flat_and_takes_only_speeds() {
        assert!(Yardstick::at(f32::NAN).is_none() && Yardstick::at(83.0).is_some());
        let road = Road::new(vec![miles::yardstick()]);
        for s in [0.0, 900.0, 1700.0, 5000.0] {
            let at = road.at(s);
            assert!(at.pos.distance(Vec3::NEG_Z * s) < 0.5, "{s}: {}", at.pos);
            assert!(road.storm(s) == 0.0 && at.curvature == 0.0);
        }
    }
}
