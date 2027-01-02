//! What the springs, the tyres and the air do to the car.

use crate::{
    BRAKE_FRONT, BUMP_TRAVEL, CATCH, CATCH_DAMP, CATCH_FROM, CLEAN_IN, Car, DIFF_LOCK, DRIVELINE,
    GRASS_DRAG, Hit, Input, LOAD_SENSITIVITY, PEAK_SLIP, ROLLING, SLIDING_GRIP, SLOW, SOIL_COSTS,
    SOILED_IN, STEP, WHEEL_INERTIA, WHEEL_RADIUS, WHEELBASE, Wheel, YAW_DAMP, hub, stubs::LOWER,
};
use glam::{Quat, Vec3};

/// What the two wheels at one end of the car have in common.
struct End {
    /// Newton metres on each.
    drive: f32,
    brake: f32,
    handbrake: f32,
    inertia: f32,
    grip: f32,
    /// What stands on each wheel at rest, newtons.
    nominal: f32,
    /// The slip angle where it grips best.
    peak: f32,
}

impl Car {
    pub(crate) fn substep(&mut self, input: &Input, hits: &[Hit; 4], dt: f32) {
        let up = self.rot * Vec3::Y;
        let mut force = Vec3::NEG_Y * self.make.mass * 9.81;
        let mut torque = Vec3::ZERO;
        self.springs(hits);
        let ends = self.ends(input);
        for (i, hit) in hits.iter().enumerate() {
            let (f, contact) = self.roll(i, &ends[i / 2], hit, dt);
            force += f;
            torque += contact.cross(f);
        }
        // The differential's locking.
        if !self.bent.lost[2] && !self.bent.lost[3] {
            let diff = (self.wheels[2].spin - self.wheels[3].spin) * 0.5;
            let share = diff * (DIFF_LOCK * dt).min(1.0);
            self.wheels[2].spin -= share;
            self.wheels[3].spin += share;
        }

        // Air.
        let v = self.vel.length();
        force -= self.vel * v * self.make.air_drag;
        force -= up * v * v * self.make.downforce;
        force += self.forward() * self.make.mass * self.boosted();

        if self.speed() > 5.0 {
            let grounded = self.wheels.iter().filter(|w| w.load > 0.0).count() as f32 / 4.0;
            // A car without a wheel isn't held straight: it should pull to that side.
            let grounded = grounded * (self.whole() * 2.0 - 1.0).max(0.0);
            // A slide one asked for is left alone, or held a little where the tyres let go at once.
            let help = if input.handbrake {
                self.make.handbrake[2]
            } else {
                1.0
            };
            torque -= up * self.catch() * self.make.inertia[1] * grounded * help;
            if input.handbrake {
                torque += self.throw(up) * grounded;
            } else {
                torque += self.calm(up) * grounded;
            }
        }

        self.moved_by(force, torque, dt);
        self.ang *= 1.0 - 0.05 * dt;
        self.pos += self.vel * dt;
        self.rot = (Quat::from_scaled_axis(self.ang * dt) * self.rot).normalize();
    }

    /// What a force and a torque, both in the world's frame, do in a moment.
    pub(crate) fn moved_by(&mut self, force: Vec3, torque: Vec3, dt: f32) {
        self.vel += force / self.make.mass * dt;
        let local = self.rot.inverse() * torque;
        let spin = self.rot.inverse() * self.ang;
        let inertia = Vec3::from(self.make.inertia);
        let gyro = spin.cross(inertia * spin);
        self.ang += self.rot * ((local - gyro) / inertia) * dt;
    }

    /// Springs, dampers and anti-roll bars: how hard each wheel is pressed to the ground.
    fn springs(&mut self, hits: &[Hit; 4]) {
        let up = self.rot * Vec3::Y;
        let mut compression = [0.0; 4];
        let mut rate = [0.0; 4];
        for i in 0..4 {
            let arm = self.rot * hub(i);
            let top = self.pos + arm;
            let n = hits[i].normal;
            let p = Vec3::new(top.x, hits[i].height, top.z);
            let away = (top - p).dot(n) / up.dot(n).max(0.3);
            let lower = if self.bent.lost[i] { LOWER } else { 0.0 };
            compression[i] = (self.make.sag() + self.make.high - away - lower).max(0.0);
            rate[i] = -(self.vel + self.ang.cross(arm)).dot(n);
        }
        for i in 0..4 {
            let x = compression[i];
            let wheel = &mut self.wheels[i];
            wheel.compression = x;
            let shown = (x - self.make.sag()).clamp(-self.make.sag(), BUMP_TRAVEL + 0.02);
            wheel.centre = hub(i) + self.bent.shift[i] + Vec3::Y * (WHEEL_RADIUS + shown);
            wheel.load = 0.0;
            if x > 0.0 {
                let damp = if rate[i] > 0.0 {
                    self.make.damp_bump
                } else {
                    self.make.damp_rebound
                };
                let stop = (x - self.make.sag() - BUMP_TRAVEL).max(0.0);
                // Anti-roll bars push down the side that's up.
                let bar = if i < 2 {
                    self.make.bar_front
                } else {
                    self.make.bar_rear
                };
                // It needs a wheel on each side to hold on to.
                let leans = if self.bent.lost[i] || self.bent.lost[i ^ 1] {
                    0.0
                } else {
                    x - compression[i ^ 1]
                };
                let load = self.make.spring * x
                    + damp * rate[i]
                    + stop * self.make.spring * 8.0
                    + leans * bar;
                wheel.load = load.clamp(0.0, self.make.mass * 9.81 * 2.0);
            }
        }
    }

    /// Front and rear.
    fn ends(&self, input: &Input) -> [End; 2] {
        let pull = 1.0 - self.bent.weak;
        let engine = self.engine_torque() * pull * self.make.ratio(self.gear) * DRIVELINE;
        let front = End {
            drive: 0.0,
            brake: self.brake * self.make.brake_torque * BRAKE_FRONT,
            handbrake: 0.0,
            inertia: WHEEL_INERTIA,
            grip: self.make.grip_front,
            nominal: self.make.mass * 9.81 / 4.0,
            peak: self.make.peaks[0],
        };
        let [held, left, ..] = if input.handbrake {
            self.make.handbrake
        } else {
            [0.0, 1.0, 0.0, 0.0]
        };
        let rear = End {
            // A limited-slip differential: the faster wheel gives to the slower one.
            // Where one is gone, the other has it all.
            drive: if self.bent.lost[2] != self.bent.lost[3] {
                engine
            } else {
                engine * 0.5
            },
            brake: self.brake * self.make.brake_torque * (1.0 - BRAKE_FRONT),
            handbrake: held,
            inertia: WHEEL_INERTIA + self.engine_inertia(),
            grip: self.make.grip_rear * left,
            nominal: self.make.mass * 9.81 / 4.0,
            peak: self.make.peaks[1],
        };
        [front, rear]
    }

    /// The force of the ground on wheel `i`, and where it works, from the centre of mass.
    fn roll(&mut self, i: usize, end: &End, hit: &Hit, dt: f32) -> (Vec3, Vec3) {
        let up = self.rot * Vec3::Y;
        let forward = self.forward();
        let wheel = &mut self.wheels[i];
        // Along the ground, where the wheel points and where it doesn't.
        let n = hit.normal;
        let heading = Quat::from_axis_angle(up, -(wheel.steer + self.bent.toe[i])) * forward;
        let along = (heading - n * heading.dot(n)).normalize();
        let across = along.cross(n);
        let top = self.rot * (hub(i) + self.bent.shift[i]);
        let lower = if self.bent.lost[i] { LOWER } else { 0.0 };
        let contact = top - up * (self.make.sag() + self.make.high - lower - wheel.compression);
        wheel.contact = self.pos + contact;
        if self.bent.lost[i] {
            return (self.scrape(i, contact, hit), contact);
        }
        let v = self.vel + self.ang.cross(contact);
        let (vx, vy) = (v.dot(along), v.dot(across));
        let (fx, fy) = wheel.grip(end, self.bent.rub[i], (vx, vy), (hit, dt));
        let load = wheel.load;
        let rolling = -(vx * 4.0).clamp(-1.0, 1.0) * load * (ROLLING + hit.drag);
        (n * load + along * (fx + rolling) + across * fy, contact)
    }

    /// A light hand on a spin, so a slide is a slide and not a spin.
    fn catch(&self) -> f32 {
        let slide = self.sideslip();
        let over = (slide.abs() - CATCH_FROM).max(0.0) * slide.signum();
        // Turn towards where it's going, and calm the turning that made it worse.
        let yaw = self.yaw_rate();
        let worse = if yaw * slide < 0.0 { yaw } else { yaw * 0.3 };
        over * CATCH - worse * CATCH_DAMP * (over.abs() * 8.0).min(1.0)
    }

    /// The drift key throws the tail out at once, and lets go as soon as it's out.
    fn throw(&self, up: Vec3) -> Vec3 {
        let out = (self.sideslip().abs() / 0.2).min(1.0);
        -up * self.steer * self.make.handbrake[3] * self.make.inertia[1] * (1.0 - out)
    }

    /// Stops it from turning faster than the front wheels ask, while the rear ones hold.
    fn calm(&self, up: Vec3) -> Vec3 {
        let v = self.speed();
        let asked = (self.wheels[0].steer + self.wheels[1].steer) * 0.5;
        let most = self.steer_g() * 9.81 / v;
        let wanted = (v * asked.tan() / WHEELBASE).clamp(-most, most);
        let yaw = self.yaw_rate();
        let over = if yaw * (yaw - wanted) > 0.0 {
            yaw - wanted
        } else {
            0.0
        };
        let rear = self.wheels[2].slip.max(self.wheels[3].slip);
        let calm = (2.0 - rear).clamp(0.0, 1.0);
        up * over * YAW_DAMP * self.make.inertia[1] * calm
    }
}

impl Wheel {
    /// Soft ground sticks to the tyre, the softer the more; the road takes it off again.
    pub(crate) fn pick_up(&mut self, hit: &Hit) {
        if self.load <= 0.0 {
            return;
        }
        // Rolling or sliding, both rub.
        let far = (self.spin.abs() * WHEEL_RADIUS + self.skid) * STEP;
        if hit.drag > 0.0 {
            let sticks = (hit.drag / GRASS_DRAG).min(1.0);
            self.soil += (sticks - self.soil).max(0.0) * (far / SOILED_IN).min(1.0);
        } else if self.soil > 0.0 {
            self.soil *= (-far / CLEAN_IN).exp();
            if self.soil < 0.01 {
                self.soil = 0.0;
            }
        }
    }

    /// Drive, brakes and the tyre: its push along and across, for its speed `(vx, vy)` that way.
    fn grip(
        &mut self,
        end: &End,
        rub: f32,
        (vx, vy): (f32, f32),
        (hit, dt): (&Hit, f32),
    ) -> (f32, f32) {
        let load = self.load;
        let reference = vx.abs().max(SLOW);
        let slip_now = (self.spin * WHEEL_RADIUS - vx) / reference;
        // Anti-lock: let go as the tyre nears its limit.
        let mut brake = end.brake;
        if vx.abs() > 3.0 {
            let over = (slip_now.abs() / PEAK_SLIP - 0.75).clamp(0.0, 0.6);
            brake *= 1.0 - over / 0.6;
        }
        brake += end.handbrake + rub;

        // The tyre: slip along and across share one grip.
        let sx = slip_now / PEAK_SLIP;
        let sy = -vy / reference / end.peak;
        let slip = sx.hypot(sy);
        // Twice the load gives a bit less than twice the grip.
        let nominal = end.nominal;
        let sensitivity = 1.0 - LOAD_SENSITIVITY * (load / nominal - 1.0).clamp(-1.0, 2.0);
        // Only between rubber and road: soft ground has little grip as it is.
        let soiled = if hit.drag > 0.0 { 0.0 } else { self.soil };
        let mu = end.grip * hit.grip * sensitivity * (1.0 - SOIL_COSTS * soiled);
        let per_slip = load * mu * tyre(slip) / slip.max(1e-4);

        // The wheel's spin is stiff against the road, so it's solved implicitly.
        let k = per_slip / PEAK_SLIP / reference;
        let r = WHEEL_RADIUS;
        let mut spin = (self.spin + dt / end.inertia * (end.drive + r * k * vx))
            / (1.0 + dt * r * r * k / end.inertia);
        // Brakes only ever slow a wheel down, and may stop it.
        let holds = brake * dt / (end.inertia + dt * r * r * k);
        spin -= spin.clamp(-holds, holds);
        self.spin = spin;
        self.angle = (self.angle + spin * dt) % std::f32::consts::TAU;
        self.slip = self.slip.max(slip * (load / 500.0).min(1.0));
        if load > 0.0 {
            let slide = (spin * r - vx).hypot(vy) * ((slip - 0.7) * 2.0).clamp(0.0, 1.0);
            self.skid = self.skid.max(slide);
        }
        (k * (spin * r - vx), per_slip * sy)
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
