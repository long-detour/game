//! The car: a rigid body on four sprung wheels with real tyre slip, and the help a keyboard needs.
//!
//! It knows nothing of roads or rendering: the world is a [`Ground`]. Metres, seconds, newtons,
//! Y up, and the car's own frame is right = +X, up = +Y, forward = -Z.

mod driver;
mod tune;

pub use driver::follow;
pub use tune::*;

use glam::{Quat, Vec3};

/// What's under (or in the way of) the car.
pub trait Ground {
    fn at(&self, x: f32, z: f32) -> Hit;

    /// Something solid (a guardrail, a tree) overlapping a ball: the way out, and how far.
    fn solid(&self, _centre: Vec3, _radius: f32) -> Option<(Vec3, f32)> {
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
            drag: 0.08,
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
    compression: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Car {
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

/// Two cars that touch push each other apart: each loses what the other gains.
pub fn bump(a: &mut Car, b: &mut Car) {
    if a.pos.distance_squared(b.pos) > 5.0 * 5.0 {
        return;
    }
    // Points round one car's edge, in the other. `out` pushes `a` away from `b`.
    let mut deepest: Option<(Vec3, Vec3, f32)> = None;
    let mut look = |edge: &Car, body: &Car, sign: f32| {
        for (x, z) in EDGE {
            let local = Vec3::new(x * HALF_WIDTH, 0.10, z * HALF_LENGTH);
            let point = edge.pos + edge.rot * local;
            if let Some((out, depth)) = body.inside(point)
                && deepest.is_none_or(|d| d.2 < depth)
            {
                deepest = Some((point, out * sign, depth));
            }
        }
    };
    look(a, b, 1.0);
    look(b, a, -1.0);
    let Some((point, out, depth)) = deepest else {
        return;
    };
    a.pos += out * depth * 0.3;
    b.pos -= out * depth * 0.3;
    let (arm_a, arm_b) = (point - a.pos, point - b.pos);
    let v = a.vel + a.ang.cross(arm_a) - b.vel - b.ang.cross(arm_b);
    let into = -v.dot(out);
    if into <= 0.0 {
        return;
    }
    let hit = into * 1.15 / (a.yields(arm_a, out) + b.yields(arm_b, out));
    let along = v + out * into;
    let slide = along.length();
    let mut push = out * hit;
    if slide > 0.01 {
        let axis = -along / slide;
        push += axis * (hit * 0.3).min(slide / (a.yields(arm_a, axis) + b.yields(arm_b, axis)));
    }
    a.kick(arm_a, push);
    b.kick(arm_b, -push);
    // Each takes half of the blow.
    a.struck(arm_a, out, into * 0.6);
    b.struck(arm_b, -out, into * 0.6);
}

const SUBSTEPS: usize = 4;
/// The fixed step [`Car::step`] is made for.
pub const STEP: f32 = 1.0 / 120.0;

impl Car {
    /// A car at rest: `origin` is the point on the ground under its middle.
    pub fn new(origin: Vec3, forward: Vec3, up: Vec3) -> Self {
        let right = forward.cross(up).normalize();
        let up = right.cross(forward).normalize();
        let rot = Quat::from_mat3(&glam::Mat3::from_cols(right, up, -forward.normalize()));
        let mut car = Self {
            pos: origin + up * CG_HEIGHT,
            rot,
            vel: Vec3::ZERO,
            ang: Vec3::ZERO,
            wheels: [Wheel::default(); 4],
            rpm: IDLE,
            gear: 1,
            shifting: 0.0,
            throttle: 0.0,
            brake: 0.0,
            steer: 0.0,
            felt: Vec3::ZERO,
            thump: 0.0,
            knock: None,
            since_shift: 9.0,
            steer_rate: 0.0,
            held: 0.0,
            eased: 0.0,
            follow: 0.0,
        };
        for (i, wheel) in car.wheels.iter_mut().enumerate() {
            wheel.compression = STATIC_SAG;
            wheel.centre = hub(i) + Vec3::Y * WHEEL_RADIUS;
        }
        car
    }

    pub fn forward(&self) -> Vec3 {
        self.rot * Vec3::NEG_Z
    }

    /// Where to draw the body: its origin is on the ground between the axles when at rest.
    pub fn model(&self) -> (Vec3, Quat) {
        (self.pos - self.rot * Vec3::Y * CG_HEIGHT, self.rot)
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

    /// One fixed step of [`STEP`] seconds.
    pub fn step(&mut self, input: &Input, ground: &impl Ground) {
        let before = self.vel;
        self.controls(input);
        self.gearbox(input);

        let hits: [Hit; 4] = std::array::from_fn(|i| {
            let p = self.pos + self.rot * (hub(i) - Vec3::Y * CG_HEIGHT);
            let mut hit = ground.at(p.x, p.z);
            hit.height += hit.rough * bumps(p.x, p.z);
            hit
        });
        for (wheel, hit) in self.wheels.iter_mut().zip(&hits) {
            wheel.rough = hit.rough;
            wheel.skid = 0.0;
            wheel.slip = 0.0;
        }
        for _ in 0..SUBSTEPS {
            self.substep(input, &hits, STEP / SUBSTEPS as f32);
        }
        self.collide(ground);

        let felt = self.rot.inverse() * ((self.vel - before) / STEP);
        self.felt += (felt.clamp_length_max(30.0) - self.felt) * (STEP / 0.08);
        self.thump *= 1.0 - STEP / 0.15;
    }

    /// From keys to pedals and front wheels.
    fn controls(&mut self, input: &Input) {
        let speed = self.speed();
        let reversing = self.gear < 0;
        let (go, stop) = if reversing {
            (input.brake, input.throttle)
        } else {
            (input.throttle, input.brake)
        };
        // Standing with no pedal pressed, it holds itself, also on a hill.
        let stop = if go < 0.05 && speed.abs() < 0.5 {
            stop.max(0.4)
        } else {
            stop
        };
        let ease = |now: &mut f32, to: f32, up: f32, down: f32| {
            let time = if to > *now { up } else { down };
            *now += (to - *now).clamp(-STEP / time, STEP / time);
        };
        ease(&mut self.throttle, go, THROTTLE_UP, THROTTLE_DOWN);
        ease(&mut self.brake, stop, BRAKE_UP, BRAKE_DOWN);

        // A spring pulls the steering to where the keys want it: quick, no jerk, no overshoot.
        let time = if input.analog {
            STEER_TIME_ANALOG
        } else if input.steer * self.steer <= 0.0 {
            // Letting go, or changing sides.
            STEER_TIME_BACK
        } else {
            STEER_TIME + STEER_TIME_SPEED * (speed.abs() / 50.0).min(1.0)
        };
        // A key is all or nothing, so a tap steers a little and holding it steers more.
        let mut wanted = input.steer.clamp(-1.0, 1.0);
        self.held = if wanted * self.steer > 0.0 || self.held == 0.0 && wanted != 0.0 {
            self.held + STEP
        } else {
            0.0
        };
        if !input.analog {
            let fast = (speed.abs() / 20.0).min(1.0);
            let first = 1.0 + (KEY_FIRST - 1.0) * fast;
            wanted *= (first + (1.0 - first) * self.held / KEY_BUILD).min(1.0);
        }
        let w = 1.0 / time;
        let pull = (wanted - self.steer) * w * w - 2.0 * w * self.steer_rate;
        self.steer_rate += pull * STEP;
        self.steer += self.steer_rate * STEP;

        // Full lock asks for what the tyres can give at this speed, and a bit more.
        let lock = self.full_lock();
        // When the tail comes out, the front wheels turn into the slide by themselves, as the
        // castor of a real car does when you loosen your hands.
        let slide = if speed > 4.0 { self.sideslip() } else { 0.0 };
        let caster = (slide.abs() - CASTER_FROM).max(0.0) * slide.signum() * CASTER;
        let along = if input.analog {
            0.0
        } else {
            FOLLOW * (WHEELBASE * input.bend).atan()
        };
        self.follow += (along - self.follow) * (STEP / 0.25);
        let angle = (self.steer * lock + caster + self.follow).clamp(-MAX_LOCK, MAX_LOCK);

        for (i, wheel) in self.wheels.iter_mut().enumerate() {
            wheel.steer = 0.0;
            if i < 2 {
                // The inner wheel turns more (Ackermann).
                let side = if i == 0 { -1.0 } else { 1.0 };
                let tan = angle.tan();
                wheel.steer = (tan / (1.0 - side * tan * TRACK * 0.5 / WHEELBASE)).atan();
            }
        }
    }

    /// The front wheels' angle when the steering is all the way over, at this speed.
    pub fn full_lock(&self) -> f32 {
        let v2 = self.speed().powi(2).max(1.0);
        ((WHEELBASE * STEER_G * 9.81 / v2).atan() + STEER_SLIP * (1.0 - self.speed().abs() / 120.0))
            .min(MAX_LOCK)
    }

    fn driven_rpm(&self) -> f32 {
        let spin = (self.wheels[2].spin + self.wheels[3].spin) * 0.5;
        spin * ratio(self.gear) * 60.0 / std::f32::consts::TAU
    }

    fn gearbox(&mut self, input: &Input) {
        self.since_shift += STEP;
        let speed = self.speed();
        if self.shifting > 0.0 {
            self.shifting -= STEP;
        }

        if self.gear > 0 && speed < 0.6 && input.brake > 0.1 && input.throttle < 0.1 {
            self.gear = -1;
        } else if self.gear < 0 && (speed > -0.6 && input.throttle > 0.1 && input.brake < 0.1) {
            self.gear = 1;
        } else if self.gear > 0 && self.shifting <= 0.0 {
            // By road speed, not wheel speed, so wheelspin doesn't shift.
            let road =
                |gear: i32| speed / WHEEL_RADIUS * ratio(gear) * 60.0 / std::f32::consts::TAU;
            // Not in the middle of a bend or a slide, and not between two dabs of the pedal.
            let busy = self.sideslip().abs() > 0.15 || self.felt.x.abs() > 4.0;
            self.eased = if self.throttle > 0.2 {
                0.0
            } else {
                self.eased + STEP
            };
            let waiting = self.eased > 0.0 && self.eased < 1.5;
            let up_at = SHIFT_UP_LAZY + (SHIFT_UP - SHIFT_UP_LAZY) * self.throttle;
            let down_at =
                SHIFT_DOWN_LAZY + (SHIFT_DOWN - SHIFT_DOWN_LAZY) * self.throttle.max(self.brake);
            let settled = self.since_shift > SHIFT_REST;
            if self.gear < GEARS.len() as i32
                && road(self.gear) > up_at
                && (settled && !busy && !waiting && self.brake < 0.1 || road(self.gear) > REDLINE)
            {
                self.shift(self.gear + 1, SHIFT_TIME);
            } else if self.gear > 1
                && settled
                && road(self.gear) < down_at
                && road(self.gear - 1) < SHIFT_UP * 0.93
            {
                self.shift(self.gear - 1, SHIFT_TIME * 0.8);
            }
        }

        // The engine: tied to the wheels, or revving freely while the clutch is open.
        let wheels = self.driven_rpm().max(0.0);
        let (to, time) = if self.shifting > 0.0 {
            (wheels.max(IDLE), 0.07)
        } else {
            // Pulling away, the clutch slips.
            let slipping = IDLE + self.throttle * (LAUNCH - IDLE);
            (wheels.max(slipping), 0.035)
        };
        self.rpm += (to - self.rpm) * (STEP / time);
        self.rpm = self.rpm.clamp(IDLE * 0.9, REDLINE + 200.0);
    }

    fn shift(&mut self, gear: i32, time: f32) {
        self.gear = gear;
        self.shifting = time;
        self.since_shift = 0.0;
    }

    fn substep(&mut self, input: &Input, hits: &[Hit; 4], dt: f32) {
        let up = self.rot * Vec3::Y;
        let forward = self.forward();
        let mut force = Vec3::NEG_Y * MASS * 9.81;
        let mut torque = Vec3::ZERO;

        // Springs, dampers, anti-roll bars.
        let mut compression = [0.0; 4];
        let mut rate = [0.0; 4];
        for i in 0..4 {
            let arm = self.rot * hub(i);
            let top = self.pos + arm;
            let n = hits[i].normal;
            let p = Vec3::new(top.x, hits[i].height, top.z);
            let away = (top - p).dot(n) / up.dot(n).max(0.3);
            compression[i] = (STATIC_SAG + CG_HEIGHT - away).max(0.0);
            rate[i] = -(self.vel + self.ang.cross(arm)).dot(n);
        }
        // Anti-roll bars push down the side that's up.
        let bar = |i: usize, stiff: f32| (compression[i] - compression[i ^ 1]) * stiff;

        let engine = self.engine_torque() * ratio(self.gear) * DRIVELINE;
        let geared = self.engine_inertia();
        for i in 0..4 {
            let front = i < 2;
            let x = compression[i];
            let wheel = &mut self.wheels[i];
            wheel.compression = x;
            let shown = (x - STATIC_SAG).clamp(-STATIC_SAG, BUMP_TRAVEL + 0.02);
            wheel.centre = hub(i) + Vec3::Y * (WHEEL_RADIUS + shown);

            let mut load = 0.0;
            if x > 0.0 {
                let damp = if rate[i] > 0.0 {
                    DAMP_BUMP
                } else {
                    DAMP_REBOUND
                };
                let stop = (x - STATIC_SAG - BUMP_TRAVEL).max(0.0);
                load = SPRING * x
                    + damp * rate[i]
                    + stop * SPRING * 8.0
                    + bar(i, if front { BAR_FRONT } else { BAR_REAR });
                load = load.clamp(0.0, MASS * 9.81 * 2.0);
            }
            wheel.load = load;

            // Along the ground, where the wheel points and where it doesn't.
            let n = hits[i].normal;
            let heading = Quat::from_axis_angle(up, -wheel.steer) * forward;
            let along = (heading - n * heading.dot(n)).normalize();
            let across = along.cross(n);
            let top = self.rot * hub(i);
            let contact = top - up * (STATIC_SAG + CG_HEIGHT - x);
            wheel.contact = self.pos + contact;
            let v = self.vel + self.ang.cross(contact);
            let (vx, vy) = (v.dot(along), v.dot(across));

            // Drive and brakes.
            let mut drive = 0.0;
            if !front {
                // A limited-slip differential: the faster wheel gives to the slower one.
                drive = engine * 0.5;
            }
            let mut brake = self.brake
                * BRAKE_TORQUE
                * if front {
                    BRAKE_FRONT
                } else {
                    1.0 - BRAKE_FRONT
                };
            let reference = vx.abs().max(SLOW);
            let slip_now = (wheel.spin * WHEEL_RADIUS - vx) / reference;
            // Anti-lock: let go as the tyre nears its limit.
            if vx.abs() > 3.0 {
                let over = (slip_now.abs() / PEAK_SLIP - 0.75).clamp(0.0, 0.6);
                brake *= 1.0 - over / 0.6;
            }
            if !front && input.handbrake {
                brake += HANDBRAKE_TORQUE;
            }

            // The tyre: slip along and across share one grip.
            let sx = slip_now / PEAK_SLIP;
            let peak = if front {
                PEAK_ANGLE_FRONT
            } else {
                PEAK_ANGLE_REAR
            };
            let sy = -vy / reference / peak;
            let slip = sx.hypot(sy);
            // Twice the load gives a bit less than twice the grip.
            let nominal = MASS * 9.81 / 4.0;
            let sensitivity = 1.0 - LOAD_SENSITIVITY * (load / nominal - 1.0).clamp(-1.0, 2.0);
            let mu = if front { GRIP_FRONT } else { GRIP_REAR } * hits[i].grip * sensitivity;
            let per_slip = load * mu * tyre(slip) / slip.max(1e-4);

            // The wheel's spin is stiff against the road, so it's solved implicitly.
            let k = per_slip / PEAK_SLIP / reference;
            let r = WHEEL_RADIUS;
            let inertia = if front {
                WHEEL_INERTIA
            } else {
                WHEEL_INERTIA + geared
            };
            let mut spin = (wheel.spin + dt / inertia * (drive + r * k * vx))
                / (1.0 + dt * r * r * k / inertia);
            // Brakes only ever slow a wheel down, and may stop it.
            let holds = brake * dt / (inertia + dt * r * r * k);
            spin -= spin.clamp(-holds, holds);
            let fx = k * (spin * r - vx);
            let fy = per_slip * sy;
            wheel.spin = spin;
            wheel.angle = (wheel.angle + spin * dt) % std::f32::consts::TAU;
            wheel.slip = wheel.slip.max(slip * (load / 500.0).min(1.0));
            if load > 0.0 {
                let slide = (spin * r - vx).hypot(vy) * ((slip - 0.7) * 2.0).clamp(0.0, 1.0);
                wheel.skid = wheel.skid.max(slide);
            }

            let rolling = -(vx * 4.0).clamp(-1.0, 1.0) * load * (ROLLING + hits[i].drag);
            let f = n * load + along * (fx + rolling) + across * fy;
            force += f;
            torque += contact.cross(f);
        }
        // The differential's locking.
        let diff = (self.wheels[2].spin - self.wheels[3].spin) * 0.5;
        let share = diff * (DIFF_LOCK * dt).min(1.0);
        self.wheels[2].spin -= share;
        self.wheels[3].spin += share;

        // Air.
        let v = self.vel.length();
        force -= self.vel * v * AIR_DRAG;
        force -= up * v * v * DOWNFORCE;

        // A light hand on a spin, so a slide is a slide and not a spin.
        let grounded = self.wheels.iter().filter(|w| w.load > 0.0).count() as f32 / 4.0;
        let slide = self.sideslip();
        if self.speed() > 5.0 && !input.handbrake {
            let over = (slide.abs() - CATCH_FROM).max(0.0) * slide.signum();
            // Turn towards where it's going, and calm the turning that made it worse.
            let yaw = self.yaw_rate();
            let worse = if yaw * slide < 0.0 { yaw } else { yaw * 0.3 };
            let help = over * CATCH - worse * CATCH_DAMP * (over.abs() * 8.0).min(1.0);
            torque -= up * help * YAW_INERTIA * grounded;
        }

        if self.speed() > 5.0 && !input.handbrake {
            let v = self.speed();
            let asked = (self.wheels[0].steer + self.wheels[1].steer) * 0.5;
            let most = STEER_G * 9.81 / v;
            let wanted = (v * asked.tan() / WHEELBASE).clamp(-most, most);
            let yaw = self.yaw_rate();
            let over = if yaw * (yaw - wanted) > 0.0 {
                yaw - wanted
            } else {
                0.0
            };
            let rear = self.wheels[2].slip.max(self.wheels[3].slip);
            let calm = (2.0 - rear).clamp(0.0, 1.0);
            torque += up * over * YAW_DAMP * calm * grounded;
        }

        self.vel += force / MASS * dt;
        let local = self.rot.inverse() * torque;
        let spin = self.rot.inverse() * self.ang;
        let inertia = Vec3::new(PITCH_INERTIA, YAW_INERTIA, ROLL_INERTIA);
        let gyro = spin.cross(inertia * spin);
        self.ang += self.rot * ((local - gyro) / inertia) * dt;
        self.ang *= 1.0 - 0.05 * dt;
        self.pos += self.vel * dt;
        self.rot = (Quat::from_scaled_axis(self.ang * dt) * self.rot).normalize();
    }

    /// At the crankshaft.
    fn engine_torque(&self) -> f32 {
        if self.shifting > 0.0 {
            return 0.0;
        }
        let wheels = self.driven_rpm();
        let pull = torque_at(self.rpm) * self.throttle;
        // Spinning wheels get a little less, as a careful right foot would.
        let spin = self.wheels[2].slip.max(self.wheels[3].slip);
        let care = 1.0 - ((spin - TRACTION_FROM) * TRACTION).clamp(0.0, TRACTION_MOST);
        let limiter = if wheels > REDLINE { 0.0 } else { 1.0 };
        let coast = if wheels > IDLE {
            (1.0 - self.throttle) * ENGINE_BRAKE * (self.rpm / REDLINE)
        } else {
            0.0
        };
        pull * care * limiter - coast
    }

    /// The engine's own weight as the driven wheels feel it, each.
    fn engine_inertia(&self) -> f32 {
        if self.shifting > 0.0 {
            0.0
        } else {
            0.5 * ENGINE_INERTIA * ratio(self.gear).powi(2)
        }
    }

    fn collide(&mut self, ground: &impl Ground) {
        // Five balls along each side and end stand for the body.
        for (x, y, z) in BODY_BALLS {
            let arm = self.rot * Vec3::new(x, y - CG_HEIGHT, z);
            let centre = self.pos + arm;
            let under = ground.at(centre.x, centre.z);
            let depth = (under.height - centre.y) * under.normal.y + BODY_RADIUS;
            if depth > 0.0 {
                self.push(arm - under.normal * BODY_RADIUS, under.normal, depth, 0.5);
            }
            if let Some((out, depth)) = ground.solid(centre, BODY_RADIUS) {
                self.push(arm - out * BODY_RADIUS, out, depth, 0.25);
            }
        }
    }

    /// Takes the speed into something away, with a little friction, and moves out of it.
    fn push(&mut self, arm: Vec3, out: Vec3, depth: f32, friction: f32) {
        self.pos += out * depth * 0.5;
        let v = self.vel + self.ang.cross(arm);
        let into = -v.dot(out);
        if into <= 0.0 {
            return;
        }
        let hit = into * 1.1 / self.yields(arm, out);
        self.kick(arm, out * hit);
        let along = v + out * into;
        let slide = along.length();
        if slide > 0.01 {
            let axis = -along / slide;
            let rub = (hit * friction).min(slide / self.yields(arm, axis));
            self.kick(arm, axis * rub);
        }
        self.struck(arm, out, into);
    }

    /// How fast a push of one newton second makes that spot go its way.
    fn yields(&self, arm: Vec3, axis: Vec3) -> f32 {
        let t = self.rot.inverse() * arm.cross(axis);
        let inertia = Vec3::new(PITCH_INERTIA, YAW_INERTIA, ROLL_INERTIA);
        1.0 / MASS + (t * t / inertia).element_sum()
    }

    fn kick(&mut self, arm: Vec3, push: Vec3) {
        let t = self.rot.inverse() * arm.cross(push);
        let inertia = Vec3::new(PITCH_INERTIA, YAW_INERTIA, ROLL_INERTIA);
        self.vel += push / MASS;
        self.ang += self.rot * (t / inertia);
    }

    fn struck(&mut self, arm: Vec3, out: Vec3, speed: f32) {
        self.thump = self.thump.max(speed);
        if self.knock.is_none_or(|k| k.speed < speed) {
            let back = self.rot.inverse();
            self.knock = Some(Knock {
                at: back * arm + Vec3::Y * CG_HEIGHT,
                push: back * out,
                speed,
            });
        }
    }

    /// How deep a point is in the body, seen from above, and the way out; `None` outside.
    fn inside(&self, point: Vec3) -> Option<(Vec3, f32)> {
        let p = self.rot.inverse() * (point - self.pos);
        let (dx, dz) = (HALF_WIDTH - p.x.abs(), HALF_LENGTH - p.z.abs());
        if dx <= 0.0 || dz <= 0.0 || !(-0.5..=0.9).contains(&p.y) {
            return None;
        }
        let out = if dx < dz {
            Vec3::X * p.x.signum()
        } else {
            Vec3::Z * p.z.signum()
        };
        Some((self.rot * out, dx.min(dz)))
    }
}

/// Where a wheel touches the ground at rest, in the model's frame.
fn hub(i: usize) -> Vec3 {
    let x = if i.is_multiple_of(2) { -0.5 } else { 0.5 };
    let z = if i < 2 { -0.5 } else { 0.5 };
    Vec3::new(x * TRACK, 0.0, z * WHEELBASE)
}

fn ratio(gear: i32) -> f32 {
    FINAL_DRIVE
        * if gear < 0 {
            -REVERSE
        } else {
            GEARS[(gear as usize).clamp(1, GEARS.len()) - 1]
        }
}

/// The share of its grip a tyre gives: rises to 1 at slip 1, then falls gently.
fn tyre(slip: f32) -> f32 {
    if slip < 1.0 {
        slip * (1.5 - 0.5 * slip * slip)
    } else {
        SLIDING_GRIP + (1.0 - SLIDING_GRIP) * (-(slip - 1.0) / 2.5).exp()
    }
}

/// -1 to 1, the same everywhere each time.
fn bumps(x: f32, z: f32) -> f32 {
    ((x * 1.7 + z * 2.9).sin() + (x * 5.3 - z * 4.1).sin() * 0.6 + (z * 9.7 + x * 7.1).sin() * 0.4)
        * 0.5
}
