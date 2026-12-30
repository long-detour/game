//! The road, for everyone: `Res<World>`.

use bevy::prelude::*;
use car::Hit;
use road::{Road, Surface};

#[derive(Resource, Default)]
pub struct TheRoad(pub Road);

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TheRoad>();
    }
}

/// The car feels the same ground that's drawn.
impl car::Ground for TheRoad {
    fn at(&self, x: f32, z: f32) -> Hit {
        let g = self.0.ground(x, z);
        match g.surface {
            Surface::Asphalt => Hit::asphalt(g.height, g.normal),
            Surface::Gravel => Hit::gravel(g.height, g.normal),
            Surface::Grass => Hit::grass(g.height, g.normal),
        }
    }

    fn solid(&self, centre: Vec3, radius: f32) -> Option<(Vec3, f32)> {
        let mut near = NEAR.take();
        near.clear();
        self.0.solids_near(centre.x, centre.z, radius, &mut near);
        // Trees and rails are upright, so only the way along the ground counts.
        let here = Vec2::new(centre.x, centre.z);
        let deepest = near
            .iter()
            .filter_map(|solid| {
                let away = here - solid.nearest(here);
                let depth = radius + solid.radius - away.length();
                let out = away.normalize_or(Vec2::Y);
                (depth > 0.0).then_some((Vec3::new(out.x, 0.0, out.y), depth))
            })
            .max_by(|a, b| a.1.total_cmp(&b.1));
        NEAR.set(near);
        deepest
    }
}

thread_local! {
    /// Kept from call to call, as this runs a thousand times a second.
    static NEAR: std::cell::Cell<Vec<road::Solid>> = const { std::cell::Cell::new(Vec::new()) };
}
