//! The car: a rigid body on four sprung wheels with real tyre slip, and the help a keyboard needs.
//!
//! It knows nothing of roads or rendering: the world is a [`Ground`]. Metres, seconds, newtons,
//! Y up, and the car's own frame is right = +X, up = +Y, forward = -Z.

mod bent;
mod boost;
mod controls;
mod driver;
mod gearbox;
mod hits;
mod make;
mod stubs;
mod tune;
mod water;
mod wheels;

pub use bent::{Bent, MOST_RUB};
pub use driver::follow;
pub use hits::{bump, crash};
pub use make::{COUPE, Make, PICKUP, RACER};
pub use tune::*;
pub use water::Water;

use glam::{Quat, Vec3};
use wreck::Wreck;

/// What's under (or in the way of) the car.
pub trait Ground {
    fn at(&self, x: f32, z: f32) -> Hit;

    /// Something solid (a guardrail, a tree) overlapping a ball: the way out, and how far.
    fn solid(&self, _centre: Vec3, _radius: f32) -> Option<(Vec3, f32)> {
        None
    }

    /// How high still water stands here, in the world, if there's any: the ground may be above it.
    fn water(&self, _x: f32, _z: f32) -> Option<f32> {
        None
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub height: f32,
    pub normal: Vec3,
    /// 1 on dry asphalt, less elsewhere.
    pub grip: f32,
    /// Size of the bumps too small for the mesh, in metres.
    pub rough: f32,
    /// Extra rolling drag, as a part of the weight.
    pub drag: f32,
}

/// What grass adds to the rolling drag. Nothing here is softer.
const GRASS_DRAG: f32 = 0.08;

impl Hit {
    pub fn asphalt(height: f32, normal: Vec3) -> Self {
        Self {
            height,
            normal,
            grip: 1.0,
            rough: 0.0015,
            drag: 0.0,
        }
    }
    pub fn gravel(height: f32, normal: Vec3) -> Self {
        Self {
            height,
            normal,
            grip: 0.78,
            rough: 0.006,
            drag: 0.03,
        }
    }
    pub fn grass(height: f32, normal: Vec3) -> Self {
        Self {
            height,
            normal,
            grip: 0.62,
            rough: 0.014,
            drag: GRASS_DRAG,
        }
    }
}

/// What the driver does. A keyboard gives 0 or 1; the car smooths it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    /// -1 left to 1 right.
    pub steer: f32,
    pub throttle: f32,
    /// Also reverses, once the car stands still.
    pub brake: f32,
    pub handbrake: bool,
    /// Asks for the boost: see `boost.rs`.
    pub boost: bool,
    /// The stick already moves smoothly, so it's followed more closely than keys.
    pub analog: bool,
    /// The road's own bend here, 1/m, right positive; 0 off the road. With keys, the wheel leans
    /// into it part of the way by itself, so a long bend doesn't need constant tapping.
    pub bend: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Wheel {
    /// The wheel's centre in the car's model frame (origin on the ground between the axles).
    pub centre: Vec3,
    /// Radians, positive to the right.
    pub steer: f32,
    /// Turned so far, radians, forward positive, wrapped to a turn.
    pub angle: f32,
    /// Rad/s.
    pub spin: f32,
    /// Newtons on the tyre; 0 in the air.
    pub load: f32,
    /// How hard the tyre works: 1 is its limit, above that it slides.
    pub slip: f32,
    /// How fast the rubber moves over the road, m/s: for noise and smoke.
    pub skid: f32,
    /// Where it touches, in the world.
    pub contact: Vec3,
    pub rough: f32,
    /// How much of the verge sticks to the tyre, 0 to 1. It costs grip until it has come off.
    pub soil: f32,
    compression: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Car {
    pub make: &'static Make,
    /// Centre of mass.
    pub pos: Vec3,
    pub rot: Quat,
    pub vel: Vec3,
    /// Rad/s, in the world's frame.
    pub ang: Vec3,
    /// Front left, front right, rear left, rear right.
    pub wheels: [Wheel; 4],
    pub rpm: f32,
    /// -1 reverse, 1 to 5.
    pub gear: i32,
    /// Above 0 while the clutch is open for a shift, seconds left.
    pub shifting: f32,
    /// The pedals and wheel as the car has them now, after smoothing.
    pub throttle: f32,
    pub brake: f32,
    pub steer: f32,
    /// What the driver feels, m/s², in the car's frame: x right, y up, z backward. Smoothed.
    pub felt: Vec3,
    /// How hard it last hit something, m/s; fades.
    pub thump: f32,
    /// The hardest knock since somebody last took it, for dents and noise.
    pub knock: Option<Knock>,
    /// What crashes have done to the way it drives.
    pub bent: Bent,
    /// How deep it is in a lake.
    pub water: Water,
    /// How much boost is left, 0 to 1, and how hard it pushes now, 0 to 1.
    pub boost: f32,
    pub pushed: f32,
    /// It ran out, and the key is still down.
    spent: bool,
    since_shift: f32,
    steer_rate: f32,
    /// Seconds the same steering key has been down.
    held: f32,
    /// Seconds since the throttle was let go.
    eased: f32,
    follow: f32,
}

/// A blow to the body.
#[derive(Clone, Copy, Debug)]
pub struct Knock {
    /// Where, in the model's frame.
    pub at: Vec3,
    /// The way it was pushed, in the model's frame: into the metal.
    pub push: Vec3,
    /// How fast it met what it hit, m/s.
    pub speed: f32,
}

const SUBSTEPS: usize = 4;
/// The fixed step [`Car::step`] is made for.
pub const STEP: f32 = 1.0 / 120.0;

impl Car {
    /// A coupe at rest: `origin` is the point on the ground under its middle.
    pub fn new(origin: Vec3, forward: Vec3, up: Vec3) -> Self {
        Self::of(&COUPE, origin, forward, up)
    }

    /// The same for any make.
    pub fn of(make: &'static Make, origin: Vec3, forward: Vec3, up: Vec3) -> Self {
        let right = forward.cross(up).normalize();
        let up = right.cross(forward).normalize();
        let rot = Quat::from_mat3(&glam::Mat3::from_cols(right, up, -forward.normalize()));
        let mut car = Self {
            make,
            pos: origin + up * make.high,
            rot,
            vel: Vec3::ZERO,
            ang: Vec3::ZERO,
            wheels: [Wheel::default(); 4],
            rpm: make.idle,
            gear: 1,
            shifting: 0.0,
            throttle: 0.0,
            brake: 0.0,
            steer: 0.0,
            felt: Vec3::ZERO,
            thump: 0.0,
            knock: None,
            bent: Bent::default(),
            water: Water::default(),
            boost: 1.0,
            pushed: 0.0,
            spent: false,
            since_shift: 9.0,
            steer_rate: 0.0,
            held: 0.0,
            eased: 0.0,
            follow: 0.0,
        };
        for (i, wheel) in car.wheels.iter_mut().enumerate() {
            wheel.compression = make.sag();
            wheel.centre = hub(i) + Vec3::Y * WHEEL_RADIUS;
        }
        car
    }

    pub fn forward(&self) -> Vec3 {
        self.rot * Vec3::NEG_Z
    }

    /// Where to draw the body: its origin is on the ground between the axles when at rest.
    pub fn model(&self) -> (Vec3, Quat) {
        (self.pos - self.rot * Vec3::Y * self.make.high, self.rot)
    }

    /// Forward speed, m/s; negative in reverse.
    pub fn speed(&self) -> f32 {
        self.vel.dot(self.forward())
    }

    /// The angle between where the car points and where it goes: positive when it goes to its
    /// right, so when the tail is out to the left.
    pub fn sideslip(&self) -> f32 {
        let v = self.rot.inverse() * self.vel;
        if v.length() < 2.0 {
            0.0
        } else {
            v.x.atan2(v.z.abs())
        }
    }

    /// Rad/s, positive when turning right.
    pub fn yaw_rate(&self) -> f32 {
        -self.ang.dot(self.rot * Vec3::Y)
    }

    /// One fixed step of [`STEP`] seconds, for a car that doesn't bend.
    pub fn step(&mut self, input: &Input, ground: &impl Ground) {
        self.advance(input, ground, None);
    }

    /// The same for one that does: `wreck` is its cage.
    pub fn step_bending(&mut self, input: &Input, ground: &impl Ground, wreck: &mut Wreck) {
        self.advance(input, ground, Some(wreck));
    }

    fn advance(&mut self, input: &Input, ground: &impl Ground, mut wreck: Option<&mut Wreck>) {
        let before = self.vel;
        self.controls(input);
        self.gearbox(input);
        self.boosts(input);

        let hits: [Hit; 4] = std::array::from_fn(|i| {
            let p = self.pos + self.rot * (hub(i) - Vec3::Y * self.make.high);
            let mut hit = ground.at(p.x, p.z);
            hit.height += hit.rough * bumps(p.x, p.z);
            hit
        });
        for (wheel, hit) in self.wheels.iter_mut().zip(&hits) {
            wheel.rough = hit.rough;
            wheel.pick_up(hit);
            wheel.skid = 0.0;
            wheel.slip = 0.0;
        }
        let water = ground.water(self.pos.x, self.pos.z);
        for _ in 0..SUBSTEPS {
            self.substep(input, &hits, STEP / SUBSTEPS as f32);
            self.float(water, STEP / SUBSTEPS as f32);
            if let Some(wreck) = &mut wreck {
                self.crumple(ground, wreck, STEP / SUBSTEPS as f32);
            }
        }
        self.collide(ground, wreck.is_some());

        let felt = self.rot.inverse() * ((self.vel - before) / STEP);
        self.felt += (felt.clamp_length_max(30.0) - self.felt) * (STEP / 0.08);
        self.thump *= 1.0 - STEP / 0.15;
    }
}

/// Where a wheel touches the ground at rest, in the model's frame.
pub(crate) fn hub(i: usize) -> Vec3 {
    let x = if i.is_multiple_of(2) { -0.5 } else { 0.5 };
    let z = if i < 2 { -0.5 } else { 0.5 };
    Vec3::new(x * TRACK, 0.0, z * WHEELBASE)
}

/// -1 to 1, the same everywhere each time.
fn bumps(x: f32, z: f32) -> f32 {
    ((x * 1.7 + z * 2.9).sin() + (x * 5.3 - z * 4.1).sin() * 0.6 + (z * 9.7 + x * 7.1).sin() * 0.4)
        * 0.5
}
