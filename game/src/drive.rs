//! Runs the car's physics at its fixed step, from the keyboard, a gamepad or the autopilot.
//!
//! `Res<Drive>` has the car for sound, camera and body: `drive.car` is the newest state and
//! `drive.pose()` the smooth place to draw it.

use crate::{
    car_body::make, front::rolls, replay::Tape, shot::Shot, touch, traffic::Others, world::TheRoad,
};
use ::traffic::Traffic;
use bevy::{input::gamepad::Gamepad, prelude::*};
use car::{Car, Input as CarInput, STEP};
use robot::crash::{Crash, Kind};
use wreck::Wreck;

pub struct DrivePlugin;

impl Plugin for DrivePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreStartup, start)
            .add_systems(Update, drive.in_set(DriveSet).run_if(rolls));
        #[cfg(target_arch = "wasm32")]
        app.add_systems(Update, tell.after(DriveSet));
    }
}

/// After this, the car is where it is this frame.
#[derive(SystemSet, Clone, PartialEq, Eq, Hash, Debug)]
pub struct DriveSet;

#[derive(Clone, Copy, Default)]
pub struct Driver {
    pub autopilot: bool,
    /// Exactly this fast, m/s, whatever the engine can do: `yardstick.rs`.
    pub holds: Option<f32>,
    /// On its way into a crash, for measuring; until you press something.
    crash: Option<Crash>,
}

impl Driver {
    /// Not you.
    pub fn drives(&self) -> bool {
        self.autopilot || self.crash.is_some()
    }
}

#[derive(Resource, Clone)]
pub struct Drive {
    pub car: Car,
    /// How it's bent.
    pub wreck: Wreck,
    before: Car,
    /// Time not yet simulated.
    left: f32,
    /// How far along the road the car is, metres.
    pub s: f32,
    /// Changes when it's put back on the road, whole again.
    pub life: u32,
    /// Who drives, if you don't.
    pub driver: Driver,
    pub input: CarInput,
    /// Nobody is in it: you're on foot.
    pub empty: bool,
    /// Nobody else is on the road, as on the race track.
    pub alone: bool,
    /// Seconds it has been in a place it can't drive out of.
    lost: f32,
    /// For pictures: slide the car from this many seconds on.
    slide_in: Option<f32>,
}

impl Drive {
    fn at(road: &TheRoad, s: f32) -> Self {
        let f = road.0.at(s);
        // In the right-hand lane. A race track has none.
        let lane = if road.0.lap().is_some() { 0.0 } else { 0.5 };
        let place = f.pos + f.right * f.half_width * lane;
        let car = Car::of(make(), place, f.fwd, f.up);
        Self {
            car,
            wreck: Wreck::new(),
            before: car,
            left: 0.0,
            s,
            life: 0,
            driver: Driver::default(),
            input: CarInput::default(),
            empty: false,
            alone: false,
            lost: 0.0,
            slide_in: None,
        }
    }

    fn runs_into(&mut self, crash: Crash, road: &TheRoad) {
        self.car = crash.car(&road.0, make());
        self.before = self.car;
        self.s = crash.from;
        self.driver.crash = Some(crash);
        self.slide_in = None;
        self.driver.autopilot = false;
    }

    /// Everybody a few seconds before the first such crash after `at`, if there is one.
    pub fn before_crash(kind: Kind, at: f32, road: &TheRoad) -> Option<(Self, Traffic)> {
        let crash = Crash::find(kind, &road.0, at)?;
        let mut drive = Self::at(road, at);
        drive.runs_into(crash, road);
        // The others are too far away to have a part in it.
        let mut traffic = Traffic::new(&road.0, crash.from, 300.0, 11);
        if kind == Kind::Car {
            traffic.stands(&road.0, crash.to);
        }
        Some((drive, traffic))
    }

    /// Back on the road, in a whole car.
    fn again(&mut self, road: &TheRoad) {
        let life = self.life + 1;
        *self = Self {
            life,
            alone: self.alone,
            ..Self::at(road, self.s)
        };
    }

    /// The same somewhere else; a robot drives on.
    pub fn back_to(&mut self, s: f32, road: &TheRoad) {
        let autopilot = self.driver.autopilot;
        self.s = s;
        self.again(road);
        self.driver.autopilot = autopilot;
    }

    /// What's done with the pedals and the wheel in the next step, by whoever drives.
    pub fn decide(&mut self, others: &Traffic, road: &TheRoad) {
        self.s = road.0.nearest(self.car.pos.x, self.car.pos.z).0;
        self.input.bend = robot::bend(&self.car, &road.0);
        if self.driver.autopilot {
            let v = self.car.speed();
            let ahead = road.0.at(self.s + 5.0 + v * 0.5);
            let target = ahead.pos + ahead.right * ahead.half_width * 0.5;
            let pace = others.pace(self.s, v).min(24.0);
            let pace = self.driver.holds.unwrap_or(pace);
            self.input = car::follow(&self.car, target, pace);
        }
        if let Some(crash) = &mut self.driver.crash {
            self.input = crash.drive(&self.car);
        }
        if let Some(left) = &mut self.slide_in {
            *left -= STEP;
            if *left < 0.0 {
                self.input = CarInput {
                    steer: 1.0,
                    throttle: 1.0,
                    handbrake: *left > -0.8,
                    ..default()
                };
            }
        }
    }

    /// One step of the physics, for this car and the others.
    pub fn step(&mut self, others: &mut Traffic, road: &TheRoad) {
        self.before = self.car;
        self.s = road.0.nearest(self.car.pos.x, self.car.pos.z).0;
        let (car, wreck) = (&mut self.car, &mut self.wreck);
        car.step_bending(&self.input, road, wreck);
        if let Some(speed) = self.driver.holds {
            let ahead = car.forward();
            car.vel += ahead * (speed - car.vel.dot(ahead));
        }
        if self.driver.holds.is_none() && !self.alone {
            others.step((car, wreck), &road.0, road);
        }
    }

    /// Between the last two steps, so it moves evenly at any frame rate.
    pub fn pose(&self) -> Transform {
        let mut pose = self.between(&self.before, &self.car);
        pose.rotation *= self.lean();
        pose
    }

    /// The body leans, squats and dives further than its springs let it, or nobody would see it from
    /// behind. The wheels don't go along.
    pub fn lean(&self) -> Quat {
        const MORE: f32 = 0.9;
        let t = self.left / STEP;
        let [fl, fr, rl, rr] = [0, 1, 2, 3].map(|i| {
            self.before.wheels[i]
                .centre
                .y
                .lerp(self.car.wheels[i].centre.y, t)
        });
        let more = |low: f32, far: f32| (low / 2.0 / far * MORE).clamp(-0.05, 0.05);
        Quat::from_rotation_x(-more(fl + fr - rl - rr, car::WHEELBASE))
            * Quat::from_rotation_z(more(fl + rl - fr - rr, car::TRACK))
    }

    /// When it is that [`Self::pose`] shows, if the newest step was at `clock`.
    pub fn drawn(&self, clock: f64) -> f64 {
        clock - f64::from(STEP - self.left)
    }

    /// The same for any car that moves in these steps: where to draw it now.
    pub fn between(&self, before: &Car, now: &Car) -> Transform {
        let t = self.left / STEP;
        let (a, b) = (before.model(), now.model());
        Transform::from_translation(a.0.lerp(b.0, t)).with_rotation(a.1.slerp(b.1, t))
    }
}

/// What the page's address asks for, for measuring: where to begin (`?at=790`, metres along the
/// road), whether the car drives itself (`?auto`), and what it runs into (`?crash=tree`).
#[cfg(target_arch = "wasm32")]
fn asked() -> (Option<f32>, bool, Option<Kind>) {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = longDetourStart)]
        fn long_detour_start() -> f32;
        #[wasm_bindgen(js_name = longDetourAuto)]
        fn long_detour_auto() -> bool;
        #[wasm_bindgen(js_name = longDetourCrash)]
        fn long_detour_crash() -> String;
    }
    let at = long_detour_start();
    let at = (at.is_finite() && at.abs() < 20_000.0).then_some(at);
    (at, long_detour_auto(), Kind::named(&long_detour_crash()))
}

/// Tells the page where on the road the car is, so that a slow frame has a place: see `?smooth`.
#[cfg(target_arch = "wasm32")]
fn tell(drive: Res<Drive>) {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = longDetourHere)]
        fn long_detour_here(s: f32);
    }
    // Where it's drawn, a little before the newest step.
    long_detour_here(drive.s - drive.car.speed() * (STEP - drive.left));
}

#[cfg(not(target_arch = "wasm32"))]
fn asked() -> (Option<f32>, bool, Option<Kind>) {
    (None, false, None)
}

fn start(mut commands: Commands, road: Res<TheRoad>, shot: Option<Res<Shot>>) {
    let (at, auto, crash) = asked();
    let crash = shot.as_ref().map_or(crash, |shot| shot.crash);
    // If nobody says: just before the sign, and on a track before the start line.
    let usual = road.0.lap().map_or(6.0, |lap| lap.length() - 14.0);
    let at = shot.as_ref().map(|shot| shot.at).or(at).unwrap_or(usual);
    let first = shot.as_ref().map_or(150.0, |shot| shot.others);
    let mut drive = Drive::at(&road, at);
    drive.driver.autopilot = auto;
    if let Some(shot) = &shot {
        // Pictures show the car on the move.
        drive.driver.autopilot = true;
        drive.slide_in = shot.slide.then_some(0.1);
        drive.car.vel = drive.car.forward() * shot.speed;
        drive.car.gear = 3;
        for wheel in &mut drive.car.wheels {
            wheel.spin = shot.speed / car::WHEEL_RADIUS;
            wheel.soil = shot.dirt.map_or(0.0, |[_, mud]| mud);
        }
        drive.before = drive.car;
    }
    let mut traffic = Traffic::new(&road.0, at, first, 11);
    if let Some(crash) = crash.and_then(|kind| Drive::before_crash(kind, at, &road)) {
        (drive, traffic) = crash;
    }
    if let Some(looks) = shot.as_ref().and_then(|shot| shot.looks) {
        for other in &mut traffic.others[..2] {
            other.looks = looks;
        }
    }
    let mut tape = Tape::default();
    if let Some(shot) = &shot {
        drive.car.vel *= shot.harder;
        for _ in 0..(shot.after / STEP) as u32 {
            tape.step(&mut drive, &mut traffic, &road);
        }
        if let Some(seconds) = shot.again {
            tape.rewind(&mut drive, &mut traffic);
            for _ in 0..(seconds / STEP) as u32 {
                tape.step(&mut drive, &mut traffic, &road);
            }
        }
    }
    commands.insert_resource(tape);
    commands.insert_resource(Others(traffic));
    commands.insert_resource(drive);
}

fn drive(
    mut drive: ResMut<Drive>,
    mut others: ResMut<Others>,
    mut tape: ResMut<Tape>,
    road: Res<TheRoad>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<&Gamepad>,
) {
    let drive = &mut *drive;
    if !tape.plays() {
        if keys.just_pressed(KeyCode::KeyR) {
            drive.again(&road);
            tape.forget();
        }
        drive.input = if drive.empty {
            CarInput {
                handbrake: true,
                ..default()
            }
        } else {
            read(&keys, &pads)
        };
        // V only asks to see it again.
        if keys.get_just_pressed().any(|key| *key != KeyCode::KeyV) {
            drive.driver.crash = None;
        }
    }

    // After a long pause (another tab), don't catch up.
    drive.left += time.delta_secs().min(0.1);
    while drive.left >= STEP {
        drive.left -= STEP;
        tape.step(drive, &mut others.0, &road);
    }
    if tape.plays() {
        return;
    }

    // On its roof, at the bottom of the lake or far out in the woods: back on the road after a
    // moment. With a drowned engine it still floats for a while.
    let water = &drive.car.water;
    let wet = water.under > 0.95;
    let stuck = water.drowned() && drive.car.vel.length() < 0.3;
    let over = (drive.car.rot * Vec3::Y).y < 0.35 && drive.car.vel.length() < 3.0;
    let far = road.0.nearest(drive.car.pos.x, drive.car.pos.z).1.abs() > 250.0;
    drive.lost = if wet || over || far {
        drive.lost + time.delta_secs()
    } else if stuck {
        drive.lost + time.delta_secs() * 0.4
    } else {
        0.0
    };
    if drive.lost > 1.5 {
        drive.again(&road);
        tape.forget();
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
        boost: keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]),
        analog: false,
        bend: 0.0,
    };
    let thumb = touch::steer();
    if thumb != 0.0 {
        (input.steer, input.analog) = (thumb, true);
    }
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
        input.boost |= pad.pressed(GamepadButton::West);
    }
    input
}
