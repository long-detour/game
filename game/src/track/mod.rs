//! The race track's surroundings: stands, pits, rails and whatever else isn't the road itself.
//! Until there's a lap to put them on, they stand along the yardstick with `?try=place`.

mod pieces;
mod place;
mod shape;
mod stand;

use crate::{look::leaves_out, world::TheRoad, yardstick::Yardstick};
use bevy::prelude::*;

pub struct TrackPlugin;

impl Plugin for TrackPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Startup,
            put_up.run_if(resource_exists::<Yardstick>.and_then(here)),
        );
    }
}

/// Whether the track's own things stand there, instead of the yardstick's plain walls.
pub fn here() -> bool {
    leaves_out("place")
}

fn put_up(
    mut commands: Commands,
    road: Res<TheRoad>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Each corner has its own paint.
    let paint = materials.add(StandardMaterial {
        perceptual_roughness: 0.75,
        ..default()
    });
    for stretch in -4..9 {
        if let Some((origin, shape)) = place::build(place::STRAIGHT, &road.0, stretch) {
            commands.spawn((
                Mesh3d(meshes.add(shape.mesh())),
                MeshMaterial3d(paint.clone()),
                Transform::from_translation(origin),
            ));
        }
    }
}
