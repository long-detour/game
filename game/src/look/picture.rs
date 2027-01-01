//! What makes a photograph of it, worked out from the finished picture and its depth: shade where
//! things meet, blur at speed, contrast, a flare. Nothing is drawn twice for it. `picture.wesl` has
//! the looks, `picture/passes.rs` the passes.

mod passes;

use super::{Weather, sun_direction};
use crate::{
    camera::{CameraSet, MainCamera},
    car_body::WheelOf,
    drive::Drive,
    quality::Quality,
};
use bevy::{
    asset::embedded_asset,
    camera::CameraUpdateSystems,
    math::{DMat4, Vec4},
    prelude::*,
    render::{
        RenderApp,
        extract_component::ExtractComponent,
        render_resource::{ShaderType, TextureUsages},
    },
};

pub struct PicturePlugin;

impl Plugin for PicturePlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "picture.wesl");
        app.add_plugins(passes::PassesPlugin)
            .add_systems(
                Update,
                develop
                    .run_if(resource_changed::<Quality>)
                    .before(CameraSet),
            )
            .add_systems(
                PostUpdate,
                follow
                    .after(CameraUpdateSystems)
                    .after(TransformSystems::Propagate),
            );
    }
}

/// For the camera whose picture it is; what the shader gets to know.
#[derive(Component, ExtractComponent, ShaderType, Clone, Copy, Default)]
#[extract_app(RenderApp)]
struct Picture {
    /// From a place in this picture to where it was in the last one.
    before: Mat4,
    /// From a place in the picture to metres on your car, which stays sharp.
    car: Mat4,
    /// Half the picture's width and height, one metre away; how near it begins; width / height.
    lens: Vec4,
    /// Where the sun is, 0 to 1 from the top left; how bright; how dark the night is.
    sun: Vec4,
    /// How long the shutter is open, in frames; how strong the shade is; how far the eye is open; the seconds.
    look: Vec4,
    /// From metres on your car to a place in the picture: the other way round than `car`.
    from_car: Mat4,
    /// Where each of your wheels is on the car, and how far it turns while the shutter is open, radians.
    hubs: [Vec4; 4],
    /// Which way each one's axle points.
    axles: [Vec4; 4],
}

/// The shutter stays open so long, whatever the frame rate. Seconds.
const SHUTTER: f32 = 1.0 / 45.0;
/// Once a wheel has turned this far, every spoke has been everywhere. Radians.
const MOST_TURNED: f32 = 1.6;

fn develop(
    mut commands: Commands,
    quality: Res<Quality>,
    camera: Single<(Entity, &mut Camera3d), With<MainCamera>>,
) {
    let (entity, mut camera) = camera.into_inner();
    camera.depth_texture_usages.0 |= TextureUsages::TEXTURE_BINDING.bits();
    if *quality > Quality::Low && !super::leaves_out("nopicture") {
        commands.entity(entity).insert(Picture::default());
    } else {
        commands.entity(entity).remove::<Picture>();
    }
}

fn follow(
    camera: Single<(&Camera, &GlobalTransform, &mut Picture)>,
    (drive, weather, time): (Res<Drive>, Res<Weather>, Res<Time>),
    wheels: Query<(&WheelOf, &Transform)>,
    mut last: Local<Option<(DMat4, Vec3)>>,
) {
    let (camera, eye, mut picture) = camera.into_inner();
    let lens = camera.clip_from_view();
    // In twice the digits: far along the road a metre and a hair are hard to tell apart.
    let clip_from_world = lens.as_dmat4() * eye.to_matrix().as_dmat4().inverse();
    let world_from_clip = clip_from_world.inverse();
    let here = eye.translation();
    // After a jump there's nothing to blur.
    let before = last
        .filter(|(_, there)| there.distance(here) < 8.0)
        .map_or(clip_from_world, |(before, _)| before);
    *last = Some((clip_from_world, here));

    let size = camera.logical_viewport_size().unwrap_or(Vec2::ONE);
    let sun = lens * eye.to_matrix().inverse() * sun_direction().extend(0.0);
    let bright = if sun.w > 0.01 {
        (1.0 - weather.night * 2.5).max(0.0) * (1.0 - weather.cloud).powi(2)
    } else {
        0.0
    };
    let place = sun.truncate().truncate() / sun.w.max(0.01) * Vec2::new(0.5, -0.5) + 0.5;
    let dt = time.delta_secs();
    // An eye opens when the sun is behind it. Towards the sun it stays: darker, the road would be lost.
    let away = eye.forward().dot(-sun_direction()).max(0.0);
    let open = (0.45 * away * (1.0 - weather.night * 2.5).max(0.0) * (1.0 - weather.cloud)).exp2();
    let shutter = if dt > 0.0 {
        (SHUTTER / dt).min(4.0)
    } else {
        0.0
    };
    let (mut hubs, mut axles) = ([Vec4::ZERO; 4], [Vec4::ZERO; 4]);
    for (&WheelOf(i), at) in &wheels {
        let turns = drive.car.wheels[i].spin * shutter * dt;
        hubs[i] = at
            .translation
            .extend(turns.clamp(-MOST_TURNED, MOST_TURNED));
        axles[i] = (at.rotation * Vec3::X).extend(0.0);
    }
    let pose = drive.pose().to_matrix().as_dmat4();
    *picture = Picture {
        before: (before * world_from_clip).as_mat4(),
        car: (pose.inverse() * world_from_clip).as_mat4(),
        lens: Vec4::new(
            1.0 / lens.x_axis.x,
            1.0 / lens.y_axis.y,
            lens.w_axis.z,
            size.x / size.y.max(1.0),
        ),
        sun: place.extend(bright).extend(weather.night),
        look: Vec4::new(shutter, 1.0, open, time.elapsed_secs_wrapped()),
        from_car: (clip_from_world * pose).as_mat4(),
        hubs,
        axles,
    };
}
