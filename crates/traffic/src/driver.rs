//! How the others drive: what each sees, and what their feet and hands do about it.

use crate::{LANE, Other, Seen};
use car::{Car, Input, STEP, WHEEL_RADIUS};
use road::Road;

/// Seconds between two looks at the road.
const EVERY: f32 = STEP * 6.0;
/// Metres from the middle where somebody stops at the edge: half on the grass.
const EDGE: f32 = 3.4;

/// Where somebody wants to be, and how fast.
struct Plan {
    /// Metres to the right of the middle.
    lane: f32,
    pace: f32,
    /// Going round somebody who stands in the way.
    round: bool,
}

impl Other {
    pub(crate) fn along(&self, road: &Road) -> f32 {
        if self.real {
            self.car.vel.dot(road.at(self.s).fwd)
        } else {
            self.speed * self.way
        }
    }

    /// Back in the lane, pointing the right way: fit to glide on out of sight.
    pub(crate) fn settled(&self, road: &Road) -> bool {
        let f = road.at(self.s);
        (self.lateral - LANE * self.way).abs() < 0.8
            && self.car.forward().dot(f.fwd) * self.way > 0.98
            && self.shaken == 0.0
            && self.help.is_none()
    }

    /// Along the lane without any physics.
    pub(crate) fn glide(&mut self, road: &Road, dt: f32) {
        let wanted = self.input.throttle;
        // Far away `throttle` holds the speed to go for, see `decide`.
        if dt > 0.0 && wanted > 1.0 {
            self.speed += (wanted - self.speed).clamp(-5.0 * dt, 2.0 * dt);
        }
        self.s += self.speed * self.way * dt;
        self.lateral += (LANE * self.way - self.lateral) * dt;
        let f = road.at(self.s);
        let mut car = Car::new(f.pos + f.right * self.lateral, f.fwd * self.way, f.up);
        car.vel = f.fwd * self.way * self.speed;
        car.gear = 3;
        for (wheel, old) in car.wheels.iter_mut().zip(self.car.wheels) {
            wheel.spin = self.speed / WHEEL_RADIUS;
            wheel.angle = (old.angle + wheel.spin * dt) % std::f32::consts::TAU;
        }
        self.car = car;
        self.stuck = 0.0;
    }

    /// Looks at the road and at the others, and moves feet and hands.
    pub(crate) fn decide(&mut self, road: &Road, seen: &[Seen], me: usize) {
        self.answers = (self.answers - EVERY).max(0.0);
        self.lets_by = (self.lets_by - EVERY).max(0.0);
        self.round = (self.round - EVERY).max(0.0);
        self.horn = self.answers > 0.0 && self.answers < 0.3;

        let mut plan = self.alone(road);
        // Is the other lane free for as long as going round somebody takes?
        let free = seen.iter().enumerate().all(|(i, seen)| {
            let gap = (seen.s - self.s) * self.way;
            i == me || seen.lateral * self.way > 0.0 || !(-15.0..170.0).contains(&gap)
        });
        for (i, seen) in seen.iter().enumerate() {
            if i != me {
                self.mind(seen, free, &mut plan);
            }
        }
        self.act(road, &plan);
    }

    /// The lane and the pace if nobody else were there.
    fn alone(&self, road: &Road) -> Plan {
        // Slower in the rain, and bends set the pace.
        let storm = road.storm(self.s + 40.0 * self.way);
        let mut pace = self.likes * (1.0 - 0.2 * storm);
        for k in 0..12 {
            let d = k as f32 * 8.0;
            let bend = road.at(self.s + d * self.way).curvature.abs().max(1e-5);
            pace = pace.min((3.2 * (1.0 - 0.3 * storm) / bend + 2.0 * 2.2 * d).sqrt());
        }
        let mut lane = LANE * self.way;
        if self.lets_by > 0.0 {
            lane += 0.9 * self.way;
            pace = pace.min(self.likes * 0.6);
        }
        if let Some(help) = self.help {
            let left = (help.at - self.s) * self.way;
            lane = EDGE * self.way;
            pace = pace.min((2.0 * 2.2 * left.max(0.0)).sqrt());
        }
        let round = self.round > 0.0;
        if round {
            lane = -LANE * self.way;
            pace = pace.min(8.0);
        }
        Plan { lane, pace, round }
    }

    /// Somebody else on the road, who may be in the way. `free`: nobody comes in the other lane.
    fn mind(&mut self, seen: &Seen, free: bool, plan: &mut Plan) {
        let v = self.speed.max(0.0);
        let gap = (seen.s - self.s) * self.way;
        let aside = (seen.lateral - self.lateral).abs();
        if !(0.0..130.0).contains(&gap) || aside > 2.0 {
            return;
        }
        let theirs = seen.speed * self.way;
        if plan.round && theirs.abs() < 1.0 && gap < 25.0 {
            // Creeps out past it.
            plan.pace = plan.pace.min(3.5);
            return;
        }
        // Room to steer round whoever stands still.
        let keep = if theirs < 1.0 { 12.0 } else { 7.5 };
        let room = (gap - keep - 0.5 * v).max(0.0);
        // Slow enough to stop behind them, or to fall in with them.
        let behind = (theirs.max(0.0).powi(2) + 2.0 * 3.5 * room).sqrt();
        plan.pace = plan.pace.min(behind);
        let meet = gap / (v - theirs).max(0.1);
        if theirs < -2.0 && meet < 3.2 {
            // Coming at me, in my lane: over to the edge, brakes and horn.
            plan.lane += 1.5 * self.way;
            self.horn = true;
            plan.pace = plan.pace.min(v * 0.6);
        } else if theirs < 1.0 && gap < 17.0 && v < 1.5 && self.help.is_none() {
            self.wait(free);
        }
    }

    /// Somebody stands in my way.
    fn wait(&mut self, free: bool) {
        self.patience -= EVERY;
        self.horn |= self.patience < 0.0;
        if self.patience < -0.7 {
            self.patience = 5.0;
            // Hooted once and nothing moved: round it, if nobody's coming.
            if free && self.real {
                self.round = 10.0;
            }
        }
    }

    fn act(&mut self, road: &Road, plan: &Plan) {
        let v = self.speed.max(0.0);
        if !self.real {
            self.input = Input {
                throttle: plan.pace.max(1.1),
                ..Input::default()
            };
            return;
        }
        if self.shaken > 0.0 {
            // Held, the brake would drive it backwards once it stands.
            let stands = self.car.speed() < 0.5;
            self.input = Input {
                brake: if stands { 0.0 } else { 1.0 },
                handbrake: stands,
                ..Input::default()
            };
            return;
        }
        let look = if plan.round {
            4.5 + v * 0.3
        } else {
            5.0 + v * 0.55
        };
        let ahead = road.at(self.s + look * self.way);
        self.input = car::follow(&self.car, ahead.pos + ahead.right * plan.lane, plan.pace);
        if plan.pace < 0.5 {
            self.input = Input {
                throttle: 0.0,
                brake: if v > 0.3 { 0.6 } else { 0.0 },
                handbrake: self.help.is_some() && v < 0.5,
                ..self.input
            };
        }
        self.stuck = if v < 0.8 && plan.pace > 3.0 {
            self.stuck + EVERY
        } else {
            0.0
        };
    }
}
