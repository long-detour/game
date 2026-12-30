//! Runs the car's physics at its fixed step, from the keyboard, a gamepad or the autopilot.
//!
//! `Res<Drive>` has the car for sound, camera and body: `drive.car` is the newest state and
//! `drive.pose()` the smooth place to draw it.

use crate::{shot::Shot, world::TheRoad};
use bevy::{input::gamepad::Gamepad, prelude::*};
use car::{Car, Input as CarInput, STEP};

pub struct DrivePlugin;

impl Plugin for DrivePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreStartup, start)
            .add_systems(Update, drive.in_set(DriveSet));
    }
}

/// After this, the car is where it is this frame.
#[derive(SystemSet, Clone, PartialEq, Eq, Hash, Debug)]
pub struct DriveSet;

#[derive(Resource)]
pub struct Drive {
    pub car: Car,
    before: Car,
    /// Time not yet simulated.
    left: f32,
    /// How far along the road the car is, metres.
    pub s: f32,
    pub autopilot: bool,
    pub input: CarInput,
}

impl Drive {
    fn at(road: &TheRoad, s: f32) -> Self {
        let f = road.0.at(s);
        // In the right-hand lane.
        let car = Car::new(f.pos + f.right * f.half_width * 0.5, f.fwd, f.up);
        Self {
            car,
            before: car,
            left: 0.0,
            s,
            autopilot: false,
            input: CarInput::default(),
        }
    }

    /// Between the last two steps, so it moves evenly at any frame rate.
    pub fn pose(&self) -> Transform {
        let t = self.left / STEP;
        let (a, b) = (self.before.model(), self.car.model());
        Transform::from_translation(a.0.lerp(b.0, t)).with_rotation(a.1.slerp(b.1, t))
    }
}

fn start(mut commands: Commands, road: Res<TheRoad>, shot: Option<Res<Shot>>) {
    let mut drive = Drive::at(&road, shot.as_ref().map_or(6.0, |shot| shot.at));
    if let Some(shot) = shot {
        // Pictures show the car on the move.
        drive.autopilot = true;
        drive.car.vel = drive.car.forward() * shot.speed;
        drive.car.gear = 3;
        for wheel in &mut drive.car.wheels {
            wheel.spin = shot.speed / car::WHEEL_RADIUS;
        }
        drive.before = drive.car;
    }
    commands.insert_resource(drive);
}

fn drive(
    mut drive: ResMut<Drive>,
    road: Res<TheRoad>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<&Gamepad>,
) {
    let drive = &mut *drive;
    if keys.just_pressed(KeyCode::KeyR) {
        *drive = Drive::at(&road, drive.s);
    }
    drive.input = read(&keys, &pads);

    // After a long pause (another tab), don't catch up.
    drive.left += time.delta_secs().min(0.1);
    while drive.left >= STEP {
        drive.left -= STEP;
        drive.before = drive.car;
        drive.s = road.0.nearest(drive.car.pos.x, drive.car.pos.z).0;
        if drive.autopilot {
            let v = drive.car.speed();
            let ahead = road.0.at(drive.s + 5.0 + v * 0.5);
            let target = ahead.pos + ahead.right * ahead.half_width * 0.5;
            drive.input = car::follow(&drive.car, target, 24.0);
        }
        drive.car.step(&drive.input, &*road);
    }
}

fn read(keys: &ButtonInput<KeyCode>, pads: &Query<&Gamepad>) -> CarInput {
    let any = |codes: &[KeyCode]| {
        if keys.any_pressed(codes.iter().copied()) {
            1.0
        } else {
            0.0
        }
    };
    let mut input = CarInput {
        steer: any(&[KeyCode::KeyD, KeyCode::ArrowRight])
            - any(&[KeyCode::KeyA, KeyCode::ArrowLeft]),
        throttle: any(&[KeyCode::KeyW, KeyCode::ArrowUp]),
        brake: any(&[KeyCode::KeyS, KeyCode::ArrowDown]),
        handbrake: keys.pressed(KeyCode::Space),
        analog: false,
    };
    for pad in pads {
        let stick = pad.left_stick().x;
        let stick = stick.signum() * ((stick.abs() - 0.08) / 0.92).max(0.0);
        if stick != 0.0 && input.steer == 0.0 {
            // Finer near the middle.
            input.steer = stick.signum() * stick.abs().powf(1.5);
            input.analog = true;
        }
        input.throttle = input
            .throttle
            .max(pad.get(GamepadButton::RightTrigger2).unwrap_or(0.0));
        input.brake = input
            .brake
            .max(pad.get(GamepadButton::LeftTrigger2).unwrap_or(0.0));
        input.handbrake |= pad.pressed(GamepadButton::South);
    }
    input
}
