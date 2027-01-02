//! Scanned things further off have fewer triangles, and so have their shadows.
use crate::{camera::MainCamera, quality::Quality};
use bevy::{light::NotShadowCaster, prelude::*};

/// A thing's model from near by, and the one for further off.
#[derive(Component)]
pub(super) struct Both {
    pub whole: Handle<Mesh>,
    pub light: Handle<Mesh>,
    /// From here on it's the light one.
    pub from: f32,
    pub is_light: bool,
    /// So small that from there on its shadow is a few pixels: it has none then.
    pub small: bool,
}

/// How far off something so wide, in metres, turns light: where it looks small.
pub(super) fn light_from(wide: f32) -> f32 {
    9.0 + 11.0 * wide
}

pub(super) fn turn(
    mut commands: Commands,
    camera: Single<&Transform, With<MainCamera>>,
    quality: Res<Quality>,
    mut things: Query<(Entity, &Transform, &mut Both, &mut Mesh3d), Without<MainCamera>>,
) {
    let further = quality.has().branches.clamp(0.7, 1.33);
    for (thing, at, mut both, mut mesh) in &mut things {
        // Not to and fro where somebody waits just there.
        let from = both.from * further + if both.is_light { -0.7 } else { 0.7 };
        let light = at.translation.distance(camera.translation) > from;
        if light != both.is_light {
            both.is_light = light;
            mesh.0 = if light {
                both.light.clone()
            } else {
                both.whole.clone()
            };
            if both.small {
                let mut thing = commands.entity(thing);
                if light {
                    thing.insert(NotShadowCaster);
                } else {
                    thing.remove::<NotShadowCaster>();
                }
            }
        }
    }
}
