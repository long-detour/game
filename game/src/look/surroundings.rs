//! What stands round your car, for its paint, chrome and glass to mirror: a cube of small pictures
//! with the car in the middle. One camera draws one side of it in every frame, so all five are never
//! older than five frames, and each costs a fraction of a picture. There's no sixth, below: what the
//! sills mirror is the road beside the car. Only what stands there is in it. Where a side is empty,
//! the paint mirrors the sky's photograph, which is sharper: see `surroundings.wesl`.
//!
//! Racing games have done it like this for long, one side after the other.

use super::bend::Bends;
use crate::{camera::MainCamera, car_body::Body, drive::Drive, quality::Quality};
use bevy::{
    camera::{
        CameraUpdateSystems, Exposure, Hdr, ManualTextureViewHandle, RenderTarget,
        primitives::{CUBE_MAP_FACES, Frustum},
        visibility::{RenderLayers, VisibilitySystems},
    },
    core_pipeline::tonemapping::{DebandDither, Tonemapping},
    light::{Cascades, ShadowFilteringMethod, SimulationLightSystems},
    prelude::*,
    render::{
        render_resource::{
            Extent3d, Texture, TextureDescriptor, TextureDimension, TextureFormat, TextureUsages,
            TextureViewDescriptor, TextureViewDimension,
        },
        renderer::{RenderDevice, RenderQueue},
        texture::{ManualTextureView, ManualTextureViews},
    },
    shape::ViewFrustum,
};

/// Pixels along a side.
const SIDE: u32 = 128;
const FORMAT: TextureFormat = TextureFormat::Rgba16Float;
/// The sky's dome is on this layer, and this camera doesn't look at it.
pub const SKY: usize = 2;
/// Nor at trees with all their branches, on this one: it sees the far picture of every tree.
pub const WITH_BRANCHES: usize = 3;
/// Nor at your own car, which would stand all round it.
pub const YOURS: usize = 4;
/// Metres. What stands further off is a hair on the paint.
const FAR: f32 = 300.0;
/// Which sides it draws, as in `CUBE_MAP_FACES`, and how near to the middle of the car what's in them
/// may be. That leaves the car itself out.
const SIDES: [(usize, f32); 5] = [(0, 1.08), (4, 2.35), (1, 1.08), (2, 1.0), (5, 2.35)];
/// The middle of the cube, over the road.
const HIGH: f32 = 0.9;
/// The first of the numbers under which Bevy knows the sides.
const VIEWS: u32 = 7100;

pub struct SurroundingsPlugin;

impl Plugin for SurroundingsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(First, mark_yours)
            .add_systems(
                PostUpdate,
                count.after(bevy::camera::visibility::VisibilitySystems::CheckVisibility),
            )
            .add_systems(PostStartup, spawn)
            .add_systems(
                PostUpdate,
                (
                    look_round
                        .after(TransformSystems::Propagate)
                        .before(CameraUpdateSystems),
                    end_far_off
                        .after(VisibilitySystems::UpdateFrusta)
                        .before(VisibilitySystems::CheckVisibility),
                    without_shadow_map
                        .after(SimulationLightSystems::UpdateDirectionalLightCascades)
                        .before(SimulationLightSystems::UpdateLightFrusta),
                ),
            );
    }
}

#[derive(Component)]
struct Round;

/// The cube, empty.
pub fn cube(device: &RenderDevice) -> Texture {
    device.create_texture(&TextureDescriptor {
        label: Some("round the car"),
        size: Extent3d {
            width: SIDE,
            height: SIDE,
            depth_or_array_layers: 6,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: FORMAT,
        usage: TextureUsages::TEXTURE_BINDING | TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    })
}

fn spawn(mut commands: Commands, bends: Res<Bends>, mut views: ResMut<ManualTextureViews>) {
    for side in 0..6 {
        let view = bends.cube().create_view(&TextureViewDescriptor {
            dimension: Some(TextureViewDimension::D2),
            base_array_layer: side,
            array_layer_count: Some(1),
            ..default()
        });
        views.insert(
            ManualTextureViewHandle(VIEWS + side),
            ManualTextureView {
                texture_view: view,
                size: UVec2::splat(SIDE),
                view_format: FORMAT,
            },
        );
    }
    commands.spawn((
        Round,
        Camera3d::default(),
        Camera {
            order: -2,
            is_active: false,
            clear_color: ClearColorConfig::Custom(Color::NONE),
            ..default()
        },
        RenderTarget::TextureView(ManualTextureViewHandle(VIEWS)),
        RenderLayers::layer(0),
        Hdr,
        Tonemapping::None,
        DebandDither::Disabled,
        ShadowFilteringMethod::Hardware2x2,
        DistanceFog::default(),
        EnvironmentMapLight::default(),
        Exposure::default(),
    ));
}

type Main = (
    &'static Camera,
    &'static Msaa,
    &'static DistanceFog,
    &'static EnvironmentMapLight,
);
type Ours = (
    &'static mut Camera,
    &'static mut RenderTarget,
    &'static mut Transform,
    &'static mut GlobalTransform,
    &'static mut Projection,
    &'static mut Msaa,
    &'static mut DistanceFog,
    &'static mut EnvironmentMapLight,
);

fn look_round(
    (quality, drive): (Res<Quality>, Res<Drive>),
    (bends, queue): (Res<Bends>, Res<RenderQueue>),
    main: Single<Main, (With<MainCamera>, Without<Round>)>,
    round: Single<Ours, With<Round>>,
    (mut turn, mut told): (Local<usize>, Local<Option<Vec2>>),
) {
    let (seen, msaa, fog, sky) = main.into_inner();
    let (mut camera, mut target, mut place, mut place_now, mut lens, mut smooth, mut haze, mut lit) =
        round.into_inner();
    let on = quality.has().round && seen.is_active && !super::leaves_out("noround");
    camera.set_if_neq_active(on);
    let (at, rot) = drive.car.model();
    let ahead = (rot * Vec3::NEG_Z).with_y(0.0).normalize_or(Vec3::NEG_Z);
    // Every side has to have been drawn once.
    let ready = on && *turn >= SIDES.len();
    let heading = if ready {
        Vec2::new(ahead.x, ahead.z)
    } else {
        Vec2::ZERO
    };
    if *told != Some(heading) {
        *told = Some(heading);
        bends.head(&queue, heading);
    }
    if !on {
        *turn = 0;
        return;
    }
    let (side, near) = SIDES[*turn % SIDES.len()];
    *turn += 1;
    *target = RenderTarget::TextureView(ManualTextureViewHandle(VIEWS + side as u32));
    *place = towards(side, at + Vec3::Y * HIGH, ahead);
    *place_now = GlobalTransform::from(*place);
    *lens = Projection::Perspective(PerspectiveProjection {
        fov: std::f32::consts::FRAC_PI_2,
        aspect_ratio: 1.0,
        near,
        near_clip_plane: Vec4::new(0.0, 0.0, -1.0, -near),
        far: FAR,
    });
    // The same as yours, so that not one shader has to be made for it.
    smooth.set_if_neq(*msaa);
    haze.clone_from(fog);
    lit.clone_from(sky);
}

/// How the camera stands that draws this side, when the car looks `ahead`.
fn towards(side: usize, at: Vec3, ahead: Vec3) -> Transform {
    let face = &CUBE_MAP_FACES[side];
    let turn = Quat::from_mat3(&Mat3::from_cols(-ahead.cross(Vec3::NEG_Y), Vec3::Y, -ahead));
    let turned = Transform::IDENTITY.looking_to(face.target, face.up);
    Transform::from_translation(at).with_rotation(turn * turned.rotation)
}

trait Switch {
    fn set_if_neq_active(&mut self, on: bool);
}

impl Switch for Mut<'_, Camera> {
    fn set_if_neq_active(&mut self, on: bool) {
        if self.is_active != on {
            self.is_active = on;
        }
    }
}

/// Your car's own parts, and what is hung on them later.
fn mark_yours(
    mut commands: Commands,
    new: Query<Entity, (Added<Mesh3d>, Without<RenderLayers>)>,
    above: Query<&ChildOf>,
    bodies: Query<(), With<Body>>,
) {
    for part in &new {
        if above.iter_ancestors(part).any(|one| bodies.contains(one)) {
            commands.entity(part).insert(RenderLayers::layer(YOURS));
        }
    }
}

/// The engine leaves out what's beside a picture, not what's too far off. This camera needs no near
/// end, so the far one is looked at in its place.
fn end_far_off(round: Single<&mut Frustum, With<Round>>) {
    let mut ends = round.into_inner();
    ends.half_spaces[ViewFrustum::NEAR_PLANE_IDX] = ends.half_spaces[ViewFrustum::FAR_PLANE_IDX];
}

/// As for the lake's mirror: the shade that was worked out beforehand will do.
fn without_shadow_map(round: Single<Entity, With<Round>>, mut suns: Query<&mut Cascades>) {
    for mut sun in &mut suns {
        if let Some(cascades) = sun.cascades.get_mut(&*round) {
            cascades.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where on which side WebGPU looks for direction `r`, -1 to 1 to the right and down.
    fn looked_up(r: Vec3) -> (usize, Vec2) {
        let a = r.abs();
        let (side, s, t, m) = if a.x >= a.y && a.x >= a.z {
            if r.x > 0.0 {
                (0, -r.z, -r.y, a.x)
            } else {
                (1, r.z, -r.y, a.x)
            }
        } else if a.y >= a.z {
            if r.y > 0.0 {
                (2, r.x, r.z, a.y)
            } else {
                (3, r.x, -r.z, a.y)
            }
        } else if r.z > 0.0 {
            (4, r.x, -r.y, a.z)
        } else {
            (5, -r.x, -r.y, a.z)
        };
        (side, Vec2::new(s, t) / m)
    }

    #[test]
    fn paint_finds_a_thing_on_the_side_it_was_drawn_on() {
        let ahead = Vec3::new(0.6, 0.0, -0.8);
        for way in [
            Vec3::new(0.9, 0.2, -0.3),
            Vec3::new(-0.9, 0.3, 0.4),
            Vec3::new(0.2, 0.9, 0.3),
            Vec3::new(0.1, -0.2, -0.9),
            Vec3::new(0.3, 0.2, 0.9),
        ] {
            // As `seen` in surroundings.wesl does it.
            let right = Vec3::new(-ahead.z, 0.0, ahead.x);
            let (side, at) = looked_up(Vec3::new(way.dot(right), way.y, way.dot(ahead)));
            assert!(SIDES.iter().any(|one| one.0 == side), "{side}");
            let seen = towards(side, Vec3::ZERO, ahead)
                .to_matrix()
                .inverse()
                .transform_vector3(way);
            assert!(seen.z < 0.0);
            let drawn = Vec2::new(seen.x, -seen.y) / -seen.z;
            assert!(
                (drawn - at).length() < 1e-3,
                "{way} on {side}: {drawn}, {at}"
            );
        }
    }
}

fn count(
    views: Query<(
        Has<Round>,
        &bevy::camera::visibility::VisibleEntities,
        &Camera,
    )>,
    things: Query<(&Mesh3d, &GlobalTransform, Option<&RenderLayers>)>,
    mut sizes: Local<bevy::platform::collections::HashMap<AssetId<Mesh>, usize>>,
    meshes: Res<Assets<Mesh>>,
    eye: Single<&GlobalTransform, With<MainCamera>>,
) {
    for (id, m) in meshes.iter() {
        if sizes.contains_key(&id) {
            continue;
        }
        let n = match m.try_indices() {
            Ok(i) => i.len() / 3,
            Err(_) => 0,
        };
        if n > 0 {
            sizes.insert(id, n);
        }
    }
    for (round, seen, camera) in &views {
        if !camera.is_active {
            continue;
        }
        let mut all = vec![];
        let mut far = [0usize; 4];
        for &e in seen.iter(std::any::TypeId::of::<Mesh3d>()) {
            let Ok((mesh, at, _)) = things.get(e) else {
                continue;
            };
            let n = sizes.get(&mesh.0.id()).copied().unwrap_or(0);
            let d = at.translation().distance(eye.translation());
            far[if d < 60.0 {
                0
            } else if d < 300.0 {
                1
            } else if d < 1000.0 {
                2
            } else {
                3
            }] += 1;
            all.push((n, d as i32));
        }
        all.sort();
        let sum: usize = all.iter().map(|a| a.0).sum();
        println!(
            "COUNT round={round} things {} triangles {sum} by distance {far:?} largest {:?}",
            all.len(),
            &all[all.len().saturating_sub(12)..]
        );
    }
}
