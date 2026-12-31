//! The road, for everyone: `Res<World>`.

use bevy::prelude::*;
use car::Hit;
use road::Road;

#[derive(Resource, Default)]
pub struct TheRoad(pub Road);

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TheRoad>();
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
