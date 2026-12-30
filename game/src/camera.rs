//! The camera: behind the car, or on its bonnet (C changes). Much of what speed feels like is
//! made here: the view widens and falls back as the car goes, leans in bends and trembles.

use crate::{
    drive::{Drive, DriveSet},
    world::TheRoad,
};
use bevy::prelude::*;

/// The one camera. `sky.rs` gives it its look, this file moves it.
#[derive(Component)]
pub struct MainCamera;

/// Set by `--cam`: the camera stays where it is.
#[derive(Component)]
pub struct Fixed;

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<View>()
            .init_resource::<Rig>()
            .add_systems(PreStartup, spawn)
            .add_systems(Update, (change, follow).chain().after(DriveSet));
    }
}

#[derive(Resource, Default, Clone, Copy, PartialEq, Eq)]
pub enum View {
    #[default]
    Chase,
    Bonnet,
}

/// What the camera remembers from frame to frame.
#[derive(Resource, Default)]
struct Rig {
    /// Which way it looks, radians to the right of -Z; `None` until the first frame.
    heading: Option<f32>,
    /// Smoothed: the car's push forward (m/s²), its pull to the side, its speed.
    push: f32,
    pull: f32,
    speed: f32,
    height: f32,
    time: f32,
}

const NARROW: f32 = 46.0;
const WIDE: f32 = 64.0;

fn spawn(mut commands: Commands) {
    commands.spawn((
        MainCamera,
        Camera3d::default(),
        Projection::from(PerspectiveProjection {
            fov: NARROW.to_radians(),
            near: 0.1,
            far: 6000.0,
            ..default()
        }),
        Transform::default(),
    ));
}

fn change(
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<&bevy::input::gamepad::Gamepad>,
    mut view: ResMut<View>,
) {
    let pad = pads
        .iter()
        .any(|pad| pad.just_pressed(GamepadButton::North));
    if keys.just_pressed(KeyCode::KeyC) || pad {
        *view = match *view {
            View::Chase => View::Bonnet,
            View::Bonnet => View::Chase,
        };
    }
}

fn follow(
    drive: Res<Drive>,
    road: Res<TheRoad>,
    time: Res<Time>,
    view: Res<View>,
    mut rig: ResMut<Rig>,
    camera: Single<(&mut Transform, &mut Projection), (With<MainCamera>, Without<Fixed>)>,
) {
    let (mut transform, mut projection) = camera.into_inner();
    let dt = time.delta_secs().min(0.1);
    let ease = |seconds: f32| 1.0 - (-dt / seconds).exp();
    let car = &drive.car;
    let pose = drive.pose();
    let speed = car.vel.length();

    let forward = pose.forward().with_y(0.0).normalize_or(Vec3::NEG_Z);
    // Between where the car points and where it goes, so a slide shows its side.
    let going = car.vel.with_y(0.0).normalize_or(forward);
    let share = 0.45 * ((car.speed() - 4.0) / 8.0).clamp(0.0, 1.0);
    let to = forward.lerp(going, share);
    let to = to.x.atan2(-to.z);

    let first = rig.heading.is_none();
    let from = rig.heading.unwrap_or(to);
    let turn =
        (to - from + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
    // It lags a little behind the turning, less the faster it goes.
    let heading = from + turn * ease(0.22 - 0.10 * (speed / 40.0).min(1.0));
    rig.heading = Some(heading);
    let jump = |now: &mut f32, to: f32, by: f32| *now += (to - *now) * if first { 1.0 } else { by };
    jump(&mut rig.push, -car.felt.z, ease(0.25));
    jump(&mut rig.pull, car.felt.x, ease(0.22));
    jump(&mut rig.speed, speed, ease(0.35));
    // Bumps reach the wheels, not the camera.
    jump(&mut rig.height, pose.translation.y, ease(0.05));
    rig.time += dt;

    let fast = (rig.speed / 50.0).min(1.0);
    // Trembles with the road under it: nothing on smooth asphalt at a walk, a lot on grass.
    let rough = car.wheels.iter().map(|w| w.rough).sum::<f32>() / 4.0;
    let shake =
        (rough * 1.2 + 0.0012 * fast * fast) * (rig.speed / 20.0).min(1.5) + car.thump * 0.01;
    let wave = |a: f32, b: f32| (rig.time * a).sin() * 0.6 + (rig.time * b + a).sin() * 0.4;

    let now = Vec3::new(heading.sin(), 0.0, -heading.cos());
    match *view {
        View::Chase => {
            // Pushed back when it pulls away, closer when it brakes.
            let back = 5.0 + 0.9 * fast + rig.push.clamp(-11.0, 6.0) * 0.07;
            let slope = pose.forward().y;
            let car_at = pose.translation.with_y(rig.height);
            let mut eye = car_at - now * back + Vec3::Y * (1.62 - 0.12 * fast - slope * back * 0.8);
            eye.y = eye.y.max(road.0.height(eye.x, eye.z) + 0.6);
            eye += Vec3::new(wave(61.0, 37.0), wave(73.0, 43.0), 0.0) * shake;
            let look = car_at + now * 6.0 + Vec3::Y * (1.05 + slope * 6.0);
            *transform = Transform::from_translation(eye).looking_at(look, Vec3::Y);
            transform.rotate_local_z(-rig.pull * 0.0035);
        }
        View::Bonnet => {
            let eye = pose.transform_point(Vec3::new(0.0, 1.12, -0.35));
            *transform = Transform::from_translation(
                eye + Vec3::new(wave(61.0, 37.0), wave(73.0, 43.0), 0.0) * shake,
            )
            .with_rotation(pose.rotation);
            // Into the bend, as a driver looks.
            transform.rotate_local_y(-(car.yaw_rate() * 0.16).clamp(-0.2, 0.2));
        }
    }

    if let Projection::Perspective(lens) = &mut *projection {
        let extra = if *view == View::Bonnet { 6.0 } else { 0.0 };
        lens.fov = (NARROW + extra + (WIDE - NARROW) * fast.powf(0.8)).to_radians();
    }
}
