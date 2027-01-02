//! The road, for everyone: `Res<World>`.

use bevy::prelude::*;
use car::Hit;
use road::Road;

#[derive(Resource, Default)]
pub struct TheRoad(pub Road);

/// Not on the race track, which has its own ground and nothing of what grows by the long road.
pub fn on_the_long_road(road: Res<TheRoad>) -> bool {
    road.0.lap().is_none()
}

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        // Until the race track is there for everybody: with the side road up to it.
        let road = if crate::look::leaves_out("world") {
            Road::world()
        } else {
            Road::default()
        };
        app.insert_resource(TheRoad(road));
    }
}

/// The car feels the same ground that's drawn, and that the robot drives.
impl car::Ground for TheRoad {
    fn at(&self, x: f32, z: f32) -> Hit {
        robot::ground(&self.0, x, z)
    }

    fn solid(&self, centre: Vec3, radius: f32) -> Option<(Vec3, f32)> {
        robot::solid(&self.0, centre, radius)
    }

    fn water(&self, _x: f32, z: f32) -> Option<f32> {
        robot::water(&self.0, z)
    }
}
