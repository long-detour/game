//! Getting out of the car and walking around: F when it stands, and F beside it to get back in.
//! How you walk is in `walk/legs.rs`; here are the keys, the mouse and what you see.

mod boat;
mod legs;

use crate::{
    camera::{CameraSet, Fixed, MainCamera},
    car_body::EYE,
    drive::{Drive, Driver},
    hud,
    replay::Tape,
    shot::Shot,
    sound::Around,
    touch,
    traffic::Others,
    world::TheRoad,
};
use ::traffic::COUNT;
use bevy::{
    ecs::system::SystemParam,
    input::{gamepad::Gamepad, mouse::AccumulatedMouseMotion},
    prelude::*,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};
use boat::Boat;
pub use boat::shore;
use legs::{Body, Legs, Place, Wish};
use road::Surface;

pub struct WalkPlugin;

impl Plugin for WalkPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Walk>()
            .init_resource::<Boat>()
            .add_systems(Startup, (spawn, boat::build))
            .add_systems(
                PostStartup,
                (begin, boat::begin).chain().run_if(resource_exists::<Shot>),
            )
            .add_systems(
                Update,
                (
                    boat::lie,
                    door,
                    walk,
                    boat::row,
                    boat::show,
                    see,
                    hold,
                    words,
                )
                    .chain()
                    .after(CameraSet),
            );
    }
}

/// You, on foot. Whether you are is `Drive::empty`.
#[derive(Resource, Default)]
pub struct Walk {
    /// Whether F would do something now: get out of a car that stands, or into one that's near.
    pub door: bool,
    legs: Legs,
    /// Where your eyes are in the boat.
    sits: Vec3,
    /// Seconds since you got out, or into the boat.
    since: f32,
    /// What the camera saw before.
    from: Transform,
    /// Whether the camera is yours.
    out: bool,
    /// Seconds the car has stood still with you in it, and whether you've ever got out.
    stood: f32,
    knows: bool,
}

/// How far from the car you can still get in, metres.
const REACH: f32 = 1.4;
/// How far you may go: farther off, the world is only made for who looks from the road.
const LEASH: f32 = 260.0;
/// Seconds in which the view goes from the car to your eyes.
const RISES: f32 = 0.7;

/// Your car, as something in the way.
fn mine(drive: &Drive) -> Body {
    let pose = drive.pose();
    Body {
        at: pose.translation,
        turned: pose.rotation,
        going: drive.car.vel,
    }
}

/// Where you stand once you're out: at your door, or at the other if there's something there.
fn beside(drive: &Drive, road: &TheRoad) -> Legs {
    let pose = drive.pose();
    let free = |spot: &Vec3| {
        car::Ground::solid(road, *spot + Vec3::Y * 0.5, 0.35).is_none_or(|(_, deep)| deep <= 0.0)
    };
    let doors = [EYE.x.signum(), -EYE.x.signum()].map(|side| {
        let spot = pose.transform_point(Vec3::new(side * 1.45, 0.0, 0.1));
        spot.with_y(road.0.height(spot.x, spot.z))
    });
    let at = doors.into_iter().find(free).unwrap_or(doors[0]);
    let ahead = pose.forward();
    Legs {
        at,
        yaw: (-ahead.x).atan2(-ahead.z),
        stands: true,
        ..default()
    }
}

/// `--walk right,ahead,turn,pitch`: a picture by somebody on foot, that far from the car.
fn begin(shot: Res<Shot>, road: Res<TheRoad>, mut drive: ResMut<Drive>, mut walk: ResMut<Walk>) {
    let Some([right, ahead, turn, pitch]) = shot.walk else {
        return;
    };
    let mut legs = beside(&drive, &road);
    let at = drive.pose().transform_point(Vec3::new(right, 0.0, -ahead));
    legs.at = at.with_y(road.0.height(at.x, at.z));
    legs.yaw -= turn.to_radians();
    legs.pitch = pitch.to_radians();
    out(&mut drive, &mut walk);
    walk.legs = legs;
}

/// On foot from the start, for pictures.
fn out(drive: &mut Drive, walk: &mut Walk) {
    (drive.driver, drive.empty) = (Driver::default(), true);
    (walk.out, walk.since) = (true, RISES);
}

/// F, or the left button on a gamepad: out, or back in.
fn door(
    mut commands: Commands,
    controls: Controls,
    (road, tape, time): (Res<TheRoad>, Res<Tape>, Res<Time<Virtual>>),
    mut drive: ResMut<Drive>,
    (mut walk, mut boat): (ResMut<Walk>, ResMut<Boat>),
    mut around: ResMut<Around>,
    camera: Single<(Entity, &Transform), With<MainCamera>>,
) {
    if tape.plays() {
        // It has the camera, and gives it back to the car.
        (drive.empty, walk.out, walk.door) = (false, false, false);
        return;
    }
    if time.is_paused() {
        return;
    }
    let pressed = controls.keys.just_pressed(KeyCode::KeyF)
        || controls
            .pads
            .iter()
            .any(|pad| pad.just_pressed(GamepadButton::West));
    let car = mine(&drive).out(walk.legs.at).1 > -REACH;
    walk.door = if boat.aboard {
        boat.landing(&road.0).is_some()
    } else if drive.empty {
        car || boat.near(&walk.legs)
    } else {
        drive.car.vel.length() < 1.0
    };
    let pressed = pressed && walk.door;
    if pressed && drive.empty && (boat.aboard || !car) {
        walk.from = *camera.1;
        boat.board(&mut walk, &road.0);
    } else if pressed && drive.empty {
        drive.empty = false;
        around.now.door = 1.0;
    } else if pressed {
        around.now.door = 1.0;
        drive.driver = Driver::default();
        drive.empty = true;
        *walk = Walk {
            legs: beside(&drive, &road),
            from: *camera.1,
            out: true,
            knows: true,
            ..default()
        };
    }
    // Also when the car was put back on the road, with you in it.
    if walk.out && !drive.empty {
        walk.out = false;
        commands.entity(camera.0).remove::<Fixed>();
    }
}

#[derive(SystemParam)]
struct Controls<'w, 's> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    pads: Query<'w, 's, &'static Gamepad>,
    buttons: Res<'w, ButtonInput<MouseButton>>,
    mouse: Res<'w, AccumulatedMouseMotion>,
}

impl Controls<'_, '_> {
    fn held(&self, keys: &[KeyCode]) -> f32 {
        f32::from(u8::from(self.keys.any_pressed(keys.iter().copied())))
    }

    /// Where you want to go, and how far you turn in `dt` seconds: to the left, and up.
    fn wish(&self, dt: f32) -> (Wish, Vec2) {
        use KeyCode::*;
        let mut to = Vec2::new(
            self.held(&[KeyD]) - self.held(&[KeyA]) + touch::steer(),
            self.held(&[KeyW, ArrowUp]) - self.held(&[KeyS, ArrowDown]),
        );
        let mut turn = Vec2::X * (self.held(&[ArrowLeft]) - self.held(&[ArrowRight])) * 2.0;
        let mut run = self.keys.any_pressed([ShiftLeft, ShiftRight]);
        let mut jump = self.keys.just_pressed(Space);
        for pad in &self.pads {
            to += pad.left_stick();
            turn += pad.right_stick() * Vec2::new(-2.6, 1.8);
            run |= pad.pressed(GamepadButton::RightTrigger2);
            jump |= pad.just_pressed(GamepadButton::South);
        }
        // The first move after the pointer is caught can be a leap.
        let moved = self.mouse.delta.clamp_length_max(250.0) * -0.0022;
        (Wish { to, run, jump }, turn * dt + moved)
    }
}

fn walk(
    controls: Controls,
    (road, time): (Res<TheRoad>, Res<Time<Virtual>>),
    drive: Res<Drive>,
    mut others: ResMut<Others>,
    mut around: ResMut<Around>,
    mut walk: ResMut<Walk>,
    boat: Res<Boat>,
) {
    around.now.step = 0.0;
    around.now.away = 0.0;
    others.0.afoot = drive.empty.then_some(walk.legs.at);
    // Photo mode has the camera while time stands still.
    if !walk.out || boat.aboard || time.is_paused() {
        return;
    }
    let dt = time.delta_secs().min(0.05);
    walk.since += dt;
    let (wish, turn) = controls.wish(dt);
    let mut cars = [mine(&drive); COUNT + 1];
    for (car, other) in cars[1..].iter_mut().zip(&others.0.others) {
        let pose = drive.between(&other.before, &other.car);
        *car = Body {
            at: pose.translation,
            turned: pose.rotation,
            going: other.car.vel,
        };
    }
    let legs = &mut walk.legs;
    legs.yaw += turn.x;
    legs.pitch = (legs.pitch + turn.y).clamp(-1.4, 1.4);
    let before = legs.at;
    let place = Place {
        ground: &road,
        water: road.0.placed(road.0.index_of(legs.at.z)).water(),
        cars: &cars,
    };
    if let Some(hard) = legs.step(dt, wish, &place) {
        around.now.step = hard;
        around.now.soft = match road.0.ground(legs.at.x, legs.at.z).surface {
            _ if place.water.is_some_and(|water| water > legs.at.y + 0.03) => 3.0,
            Surface::Asphalt => 0.0,
            Surface::Gravel => 1.0,
            Surface::Grass => 2.0,
        };
    }
    let far = |p: Vec3| p.distance(drive.car.pos);
    if far(legs.at) > LEASH && far(legs.at) > far(before) {
        legs.at = before;
    }
    around.now.away = far(legs.at);
}

/// The camera goes to your eyes.
fn see(
    mut commands: Commands,
    (walk, boat): (Res<Walk>, Res<Boat>),
    time: Res<Time<Virtual>>,
    camera: Single<(Entity, &mut Transform, &mut Projection, Has<Fixed>), With<MainCamera>>,
) {
    if !walk.out || time.is_paused() {
        return;
    }
    let (camera, mut eye, mut lens, fixed) = camera.into_inner();
    if !fixed {
        commands.entity(camera).insert(Fixed);
    }
    let legs = &walk.legs;
    let eyes = if boat.aboard { walk.sits } else { legs.eyes() };
    let yours = Transform::from_translation(eyes).with_rotation(Quat::from_euler(
        EulerRot::YXZ,
        legs.yaw,
        legs.pitch,
        0.0,
    ));
    let t = (walk.since / RISES).clamp(0.0, 1.0);
    let t = t * t * (3.0 - 2.0 * t);
    *eye = Transform {
        translation: walk.from.translation.lerp(yours.translation, t),
        rotation: walk.from.rotation.slerp(yours.rotation, t),
        ..default()
    };
    if let Projection::Perspective(lens) = &mut *lens {
        lens.fov += (60f32.to_radians() - lens.fov) * t;
    }
}

/// The mouse turns your head, so its pointer is caught. Esc lets it go in a browser, and a click
/// catches it again; without it, moving the mouse still turns you.
fn hold(
    walk: Res<Walk>,
    controls: Controls,
    time: Res<Time<Virtual>>,
    cursor: Option<Single<&mut CursorOptions, With<PrimaryWindow>>>,
) {
    let Some(cursor) = cursor else { return };
    let mut cursor = cursor.into_inner();
    let click = controls.buttons.just_pressed(MouseButton::Left);
    let wants = walk.out && !time.is_paused() && !click && !touch::here();
    let mode = if wants {
        CursorGrabMode::Locked
    } else {
        CursorGrabMode::None
    };
    if cursor.grab_mode != mode {
        (cursor.grab_mode, cursor.visible) = (mode, !wants);
    }
}

#[derive(Component)]
struct Words;
#[derive(Component)]
struct Said;

fn spawn(mut commands: Commands) {
    commands
        .spawn((
            Words,
            Visibility::Hidden,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                bottom: px(92),
                justify_content: JustifyContent::Center,
                ..default()
            },
        ))
        .with_child((Said, hud::note("")));
}

const HOW: &str = "W A S D to walk    mouse to look    Shift to run    Space to jump";
const ROW: &str = "W A S D to row    F at the shore to get out";
const IN: &str = "F  get in";
const LAND: &str = "F  get out";
const OUT: &str = "F  get out and walk";

fn words(
    drive: Res<Drive>,
    time: Res<Time<Virtual>>,
    mut walk: ResMut<Walk>,
    boat: Res<Boat>,
    mut shown: Single<&mut Visibility, With<Words>>,
    mut said: Single<&mut Text, With<Said>>,
) {
    let stands = drive.car.vel.length() < 0.3 && !drive.driver.drives();
    walk.stood = if stands {
        walk.stood + time.delta_secs()
    } else {
        0.0
    };
    let words = if walk.out {
        if walk.since < 7.0 {
            Some(if boat.aboard { ROW } else { HOW })
        } else if boat.aboard {
            walk.door.then_some(LAND)
        } else {
            walk.door.then_some(IN)
        }
    } else {
        // Where you stopped on the way, until you've done it once; the start has words of its own.
        let stopped = drive.s > 60.0 && walk.stood > 1.5 && !walk.knows;
        (stopped && !touch::here()).then_some(OUT)
    };
    shown.set_if_neq(if words.is_some() {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
    if let Some(words) = words
        && said.0 != words
    {
        said.0 = words.into();
    }
}
