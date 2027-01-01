//! The sun's further shadow map holds the same metres in fewer of its pixels.
//!
//! In `high` it begins where a pixel of the screen already covers some centimetres. Finer shadows
//! than the screen shows cost the graphics card as much as any, above all those of leaves, where
//! each pixel of the map asks the leaf's photograph whether it's there.

use crate::camera::MainCamera;
use bevy::{
    light::{Cascades, SimulationLightSystems},
    prelude::*,
};

pub struct FarMapPlugin;

impl Plugin for FarMapPlugin {
    fn build(&self, app: &mut App) {
        let sizes = [("far75", 0.75), ("far66", 0.66), ("far50", 0.5)];
        let size = sizes.into_iter().find(|(word, _)| super::leaves_out(word));
        if let Some((_, part)) = size {
            app.insert_resource(Part(part)).add_systems(
                PostUpdate,
                smaller
                    .after(SimulationLightSystems::UpdateDirectionalLightCascades)
                    .before(SimulationLightSystems::UpdateLightFrusta),
            );
        }
    }
}

/// How much of the map's width and height is used.
#[derive(Resource, Clone, Copy)]
struct Part(f32);

fn smaller(
    part: Res<Part>,
    eye: Single<Entity, With<MainCamera>>,
    map: Res<bevy::light::DirectionalLightShadowMap>,
    mut suns: Query<&mut Cascades>,
) {
    for mut sun in &mut suns {
        let Some(maps) = sun.cascades.get_mut(&*eye) else {
            continue;
        };
        for map_ in maps.iter_mut().skip(1) {
            let scale = Mat4::from_scale(Vec3::new(part.0, part.0, 1.0));
            map_.clip_from_cascade = scale * map_.clip_from_cascade;
            map_.clip_from_world = on_the_grid(scale * map_.clip_from_world, map.size);
            map_.texel_size /= part.0;
        }
    }
}

/// Moved by less than a pixel, so that the map's pixels lie on the same places of the world in every
/// frame. Shadows would shimmer otherwise.
fn on_the_grid(clip_from_world: Mat4, pixels: usize) -> Mat4 {
    let half = pixels as f32 * 0.5;
    let mut all = clip_from_world;
    all.w_axis.x = (all.w_axis.x * half).round() / half;
    all.w_axis.y = (all.w_axis.y * half).round() / half;
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_stays_on_its_pixel() {
        let turned = Mat4::from_rotation_y(0.6) * Mat4::from_scale(Vec3::splat(0.01));
        let p = Vec3::new(3.0, 1.0, -7.0);
        let pixel = |x: f32| {
            let seen = on_the_grid(Mat4::from_translation(Vec3::new(x, x, 0.0)) * turned, 4096);
            (seen.project_point3(p).x * 2048.0).rem_euclid(1.0)
        };
        for x in [0.1, 0.1234, 0.377] {
            assert!((pixel(x) - pixel(0.0)).abs() < 0.01, "{x}");
        }
    }
}
