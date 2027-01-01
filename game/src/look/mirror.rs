//! What the lake and the wet road mirror on `high` and `ultra`: a second camera, as far below them as
//! yours is above, draws what stands there into an image, and `water.wesl` and `ground.wesl` look it
//! up. After Bevy's example `mirror`. Only while there's water in view or the road is wet.

use super::{
    Lit, Weather,
    ground::{GroundMaterial, Skins, WaterMaterial},
    plants::Far,
    sky::ONLY_SHADOWS,
    surroundings::{EVERYTHING, SKY, WITH_BRANCHES, YOURS, mark_yours},
};
use crate::{
    camera::MainCamera,
    drive::Drive,
    early::{Early, Turn},
    quality::Quality,
    shot::Shot,
    world::TheRoad,
};
use bevy::{
    camera::{CameraUpdateSystems, Exposure, Hdr, RenderTarget, visibility::RenderLayers},
    core_pipeline::tonemapping::{DebandDither, Tonemapping},
    light::{Cascades, ShadowFilteringMethod, SimulationLightSystems},
    prelude::*,
    render::render_resource::TextureFormat,
};

/// For what only your own eyes see, and the lake doesn't mirror: the water itself, rain,
/// and what brings its own mirror image.
pub const NOT_MIRRORED: usize = 1;

/// So many seconds until the wet road mirrors all it can.
const COMES_UP: f32 = 1.5;

pub struct MirrorPlugin;

impl Plugin for MirrorPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Mirror>()
            .add_systems(PostStartup, spawn)
            .add_systems(First, hide.after(mark_yours))
            // Here, as Bevy forgets what was in view early in `PostUpdate`.
            .add_systems(PreUpdate, (look_for_water, look_at_the_road).chain())
            .add_systems(
                PostUpdate,
                (
                    (fit, follow)
                        .chain()
                        .after(TransformSystems::Propagate)
                        .before(CameraUpdateSystems),
                    without_shadow_map
                        .after(SimulationLightSystems::UpdateDirectionalLightCascades)
                        .before(SimulationLightSystems::UpdateLightFrusta),
                ),
            );
    }
}

/// A flat mirror: all points `p` with `p.dot(up) == height`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Plane {
    up: Vec3,
    height: f32,
    road: bool,
    /// 1 when it has only just come, 0 from a second later on.
    faint: f32,
}

impl Plane {
    fn water(level: f32) -> Self {
        Self {
            up: Vec3::Y,
            height: level,
            road: false,
            faint: 0.0,
        }
    }

    /// For `mirror` in light.wesl. How faint it is on the road goes behind the point.
    pub fn numbers(&self) -> [f32; 4] {
        let kind = if self.road {
            2.0 + 0.99 * self.faint
        } else {
            1.0
        };
        [self.height, kind, self.up.x, self.up.z]
    }
}

#[derive(Resource)]
pub struct Mirror {
    /// What mirrors right now, if anything does.
    pub plane: Option<Plane>,
    /// So many frames it still has to look at what you see, before it's used for the first time.
    /// Nothing shows that, but then its shaders are ready before the first lake, those for your car,
    /// too.
    rehearses: u8,
    /// How far it has come up on the wet road, which at the start shows before this is ready.
    up: f32,
    /// To measure what it costs.
    off: bool,
}

impl FromWorld for Mirror {
    fn from_world(world: &mut World) -> Self {
        // A picture doesn't wait for that.
        let shot = world.contains_resource::<Shot>();
        Self {
            plane: None,
            rehearses: if shot { 0 } else { 6 },
            up: if shot { 1.0 } else { 0.0 },
            off: super::leaves_out("nomirror"),
        }
    }
}

#[derive(Component)]
struct MirrorCamera;

type New<M> = (Added<MeshMaterial3d<Lit<M>>>, Without<RenderLayers>);

type Neither = (
    Added<Mesh3d>,
    Without<RenderLayers>,
    Without<MeshMaterial3d<Lit<GroundMaterial>>>,
    Without<MeshMaterial3d<Lit<Far>>>,
);

/// To measure what each kind of thing costs in the mirror: `?try=mirrorland` takes the land out of it,
/// `mirrorfar` the far pictures of trees, `mirrorrest` all that's neither. The sky, the branches and
/// the car have layers of their own.
fn hide(
    mut commands: Commands,
    lands: Query<Entity, New<GroundMaterial>>,
    fars: Query<Entity, New<Far>>,
    rest: Query<Entity, Neither>,
    mut out: Local<Option<[bool; 3]>>,
) {
    let [land, far, others] = *out
        .get_or_insert_with(|| ["mirrorland", "mirrorfar", "mirrorrest"].map(super::leaves_out));
    let hidden = (lands.iter().filter(|_| land))
        .chain(fars.iter().filter(|_| far))
        .chain(rest.iter().filter(|_| others));
    for one in hidden {
        commands
            .entity(one)
            .insert(RenderLayers::from_layers(&[NOT_MIRRORED, ONLY_SHADOWS]));
    }
}

/// Before there's anything to mirror, and on `low` and `normal`: one pixel with nothing in it.
pub fn nothing(size: UVec2) -> Image {
    Image::new_target_texture(size.x, size.y, TextureFormat::Rgba16Float, None)
}

fn spawn(
    mut commands: Commands,
    main: Single<Entity, With<MainCamera>>,
    skins: Res<Skins>,
    waters: Res<Assets<Lit<WaterMaterial>>>,
) {
    let mut sees = RenderLayers::from_layers(&EVERYTHING);
    for (word, layer) in [
        ("mirrorsky", SKY),
        ("mirrorbranches", WITH_BRANCHES),
        ("mirrorcar", YOURS),
    ] {
        if super::leaves_out(word) {
            sees = sees.without(layer);
        }
    }
    commands
        .entity(*main)
        .insert(RenderLayers::from_layers(&EVERYTHING).with(NOT_MIRRORED));
    let Some(water) = waters.get(&skins.water) else {
        return;
    };
    commands.spawn((
        MirrorCamera,
        sees,
        Camera3d::default(),
        crate::night::small_grid(),
        Camera {
            order: -1,
            is_active: false,
            // A mirror image has its triangles the wrong way round.
            invert_culling: true,
            clear_color: ClearColorConfig::Custom(Color::NONE),
            ..default()
        },
        RenderTarget::Image(water.base.mirror.clone().into()),
        Hdr,
        Msaa::Off,
        Tonemapping::None,
        DebandDither::Disabled,
        ShadowFilteringMethod::Hardware2x2,
        DistanceFog::default(),
        EnvironmentMapLight::default(),
        Exposure::default(),
    ));
}

/// The image is as large as the setting says, a part of the window.
fn fit(
    quality: Res<Quality>,
    main: Single<&Camera, With<MainCamera>>,
    skins: Res<Skins>,
    mut waters: ResMut<Assets<Lit<WaterMaterial>>>,
    mut grounds: ResMut<Assets<Lit<GroundMaterial>>>,
    mut images: ResMut<Assets<Image>>,
    mut last: Local<UVec2>,
) {
    let part = quality.has().mirror;
    let window = main.physical_target_size().unwrap_or(UVec2::ONE);
    let size = (window.as_vec2() * part).as_uvec2().max(UVec2::ONE);
    if *last == size {
        return;
    }
    *last = size;
    if let Some(water) = waters.get_mut(&skins.water) {
        // `into_inner` marks it as changed, or it would go on looking at the old image.
        let _ = images.insert(&water.into_inner().base.mirror, nothing(size));
    }
    if let Some(ground) = grounds.get_mut(&skins.ground) {
        ground.into_inner();
    }
}

type Copied = (
    &'static GlobalTransform,
    &'static Projection,
    &'static DistanceFog,
    &'static EnvironmentMapLight,
);
type Below = (
    &'static mut Camera,
    &'static mut Transform,
    &'static mut GlobalTransform,
    &'static mut Projection,
    &'static mut DistanceFog,
    &'static mut EnvironmentMapLight,
);

/// The nearest water that was in view in the last frame, unless one is under it.
fn look_for_water(
    (quality, early): (Res<Quality>, Early),
    main: Single<&GlobalTransform, With<MainCamera>>,
    waters: Query<
        (&GlobalTransform, &ViewVisibility),
        (
            With<MeshMaterial3d<Lit<WaterMaterial>>>,
            Without<MainCamera>,
        ),
    >,
    mut mirror: ResMut<Mirror>,
) {
    mirror.plane = None;
    if quality.has().mirror == 0.0 || mirror.off {
        return;
    }
    if mirror.rehearses > 0 {
        if !early.waits(Turn::Mirror) {
            mirror.rehearses -= 1;
        }
        return;
    }
    let eye = main.translation();
    let nearest = waters
        .iter()
        .filter(|(_, seen)| seen.get())
        .map(|(at, _)| at.translation())
        .min_by(|a, b| (a.z - eye.z).abs().total_cmp(&(b.z - eye.z).abs()));
    let level = nearest.map(|at| at.y).filter(|level| eye.y > level + 0.05);
    mirror.plane = level.map(Plane::water);
}

/// On a wet road it's the road instead: as flat as it lies for the next metres ahead of the car.
fn look_at_the_road(
    (quality, weather): (Res<Quality>, Res<Weather>),
    (drive, road, time): (Res<Drive>, Res<TheRoad>, Res<Time>),
    main: Single<&GlobalTransform, With<MainCamera>>,
    mut mirror: ResMut<Mirror>,
) {
    if weather.wet < 0.05 || quality.has().mirror == 0.0 || mirror.off || mirror.rehearses > 0 {
        return;
    }
    let (from, to) = (road.0.at(drive.s - 4.0), road.0.at(drive.s + 18.0));
    let up = from.right.cross(to.pos - from.pos).normalize();
    let plane = Plane {
        up,
        height: up.dot(from.pos),
        road: true,
        faint: 1.0 - mirror.up,
    };
    if main.translation().dot(up) > plane.height + 0.05 {
        mirror.plane = Some(plane);
        mirror.up = (mirror.up + time.delta_secs() / COMES_UP).min(1.0);
    }
}

fn follow(
    (mirror, quality, early): (Res<Mirror>, Res<Quality>, Early),
    main: Single<Copied, (With<MainCamera>, Without<MirrorCamera>)>,
    below: Single<Below, With<MirrorCamera>>,
) {
    let (eye, projection, fog, sky) = main.into_inner();
    let (mut camera, mut place, mut place_now, mut projection_below, mut fog_below, mut sky_below) =
        below.into_inner();
    let rehearses = mirror.rehearses > 0
        && !mirror.off
        && quality.has().mirror > 0.0
        && !early.waits(Turn::Mirror);
    camera.is_active = rehearses || mirror.plane.is_some();
    let (true, Projection::Perspective(lens)) = (camera.is_active, projection) else {
        return;
    };
    let (mut world, mut lens) = (eye.to_matrix(), lens.clone());
    if let Some(plane) = &mirror.plane {
        world = mirrored(&world, plane);
        lens.near_clip_plane = above(world, plane);
        if plane.road {
            // What stands further off is a line in a puddle, and the haze has it.
            lens.far = 260.0;
        }
    }
    *place = Transform::from_matrix(world);
    *place_now = GlobalTransform::from(world);
    *projection_below = Projection::Perspective(lens);
    fog_below.clone_from(fog);
    sky_below.clone_from(sky);
}

/// Where the camera stands and looks in the mirror.
fn mirrored(eye: &Mat4, Plane { up, height, .. }: &Plane) -> Mat4 {
    let turned = |v: Vec3| (v - 2.0 * v.dot(*up) * *up).extend(0.0);
    let over = Mat4::from_cols(
        turned(Vec3::X),
        turned(Vec3::Y),
        turned(Vec3::Z),
        (2.0 * height * *up).extend(1.0),
    );
    over * *eye
}

/// The plane it sees nothing below, as the camera has it: just over the mirror.
fn above(world: Mat4, Plane { up, height, .. }: &Plane) -> Vec4 {
    world.transpose() * up.extend(-(height + 0.01))
}

/// A second shadow map would draw everything near twice. Without it, `sunshine` in light.wesl takes
/// the shade that was worked out beforehand.
fn without_shadow_map(below: Single<Entity, With<MirrorCamera>>, mut suns: Query<&mut Cascades>) {
    for mut sun in &mut suns {
        if let Some(cascades) = sun.cascades.get_mut(&*below) {
            cascades.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mirror_shows_a_thing_where_the_eye_sees_its_place_in_the_water() {
        let eye =
            Transform::from_xyz(3.0, 7.0, -20.0).looking_at(Vec3::new(40.0, 1.0, -60.0), Vec3::Y);
        let level = 2.0;
        let world = mirrored(&eye.to_matrix(), &Plane::water(level));
        // A lantern, and the spot below the water where its image seems to be.
        let lantern = Vec3::new(90.0, 22.0, -110.0);
        let image = lantern.with_y(2.0 * level - lantern.y);
        let real = world.inverse().transform_point3(lantern);
        let seen = eye.to_matrix().inverse().transform_point3(image);
        assert!((real - seen).length() < 1e-3);
        let plane = above(world, &Plane::water(level));
        assert!(plane.dot(real.extend(1.0)) > 0.0);
        let sunk = world
            .inverse()
            .transform_point3(lantern.with_y(level - 1.0));
        assert!(plane.dot(sunk.extend(1.0)) < 0.0);
    }
}
