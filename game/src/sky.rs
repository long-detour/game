//! Placeholder for silver-cocoa-53's sky: a low sun, ahead and to the left.

use bevy::prelude::*;

/// From the ground to the sun: fixed, as every mile heads -Z.
pub fn sun_direction() -> Vec3 {
    Vec3::new(-0.55, 0.19, -0.81).normalize()
}

pub struct SkyPlugin;

impl Plugin for SkyPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(Color::srgb(0.85, 0.65, 0.5)))
            .add_systems(Startup, |mut commands: Commands| {
                commands.spawn((
                    DirectionalLight {
                        color: Color::srgb(1.0, 0.8, 0.6),
                        illuminance: 9_000.0,
                        shadow_maps_enabled: true,
                        ..default()
                    },
                    Transform::default().looking_to(-sun_direction(), Vec3::Y),
                ));
            });
    }
}
