//! The others on the road. Near you each is a real [`Car`] with a driver who keeps to the right,
//! brakes for bends and for whoever is in front, and swerves and hoots if you come at them. Far
//! away they glide along their lane, which costs next to nothing. No engine and no screen.
//!
//! They only ask the road where it goes, so a new mile has traffic by itself.

use car::{Car, Ground, Input, STEP, WHEEL_RADIUS};
use glam::Vec3;
use road::Road;

/// How many share the road with you.
pub const COUNT: usize = 7;
/// Within this many metres of you they have real physics.
const REAL: f32 = 170.0;
/// Nobody appears or vanishes nearer than this.
const HIDDEN: f32 = 330.0;
const LANE: f32 = 1.8;

/// Whether somebody who looks like that drives a camper van: about one in four.
pub fn camper(looks: u32) -> bool {
    (looks / 6).is_multiple_of(4)
}

#[derive(Clone, Copy, Debug)]
pub struct Other {
    pub car: Car,
    /// Before the last step, for drawing in between.
    pub before: Car,
    /// Where along the road.
    pub s: f32,
    /// 1 goes your way, -1 comes towards you.
    pub way: f32,
    /// The speed they like, m/s.
    pub likes: f32,
    /// Which paint, or whatever else tells them apart: any number.
    pub looks: u32,
    pub real: bool,
    /// Hooting.
    pub horn: bool,
    /// Shaken: seconds until they drive on after a knock.
    pub shaken: f32,
    pub input: Input,
    /// Changes when it becomes somebody else.
    pub life: u32,
    lateral: f32,
    speed: f32,
    stuck: f32,
    patience: f32,
    /// Going round somebody who stands in the way: seconds left.
    round: f32,
    /// You hooted from behind: over to the edge until this many seconds are over.
    lets_by: f32,
    /// Seconds until the short hoot back is over.
    answers: f32,
}

pub struct Traffic {
    pub others: Vec<Other>,
    seed: u32,
    tick: usize,
}

/// Somebody or something on the road, as a driver sees it.
#[derive(Clone, Copy)]
struct Seen {
    s: f32,
    lateral: f32,
    /// Along the road, m/s, the way `s` grows.
    speed: f32,
}

impl Traffic {
    /// Everybody in their place around somebody at `s`, with a car `first` metres in front.
    pub fn new(road: &Road, s: f32, first: f32, seed: u32) -> Self {
        let mut traffic = Self {
            others: vec![],
            seed,
            tick: 0,
        };
        for i in 0..COUNT {
            // The first is close enough to meet in the first minute, and not in your face.
            let (at, way) = match i {
                0 => (s + first, 1.0),
                1 => (s + first * 2.2, -1.0),
                _ => traffic.place(s, 20.0),
            };
            let other = traffic.somebody(road, at, way);
            traffic.others.push(other);
        }
        traffic
    }

    fn random(&mut self) -> f32 {
        self.seed = self
            .seed
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        (self.seed >> 8) as f32 / 16_777_216.0
    }

    /// Somewhere out of sight of somebody at `s` who goes at `speed`, with room around it.
    fn place(&mut self, s: f32, speed: f32) -> (f32, f32) {
        let mut best = (0.0, (s + 700.0, -1.0));
        for _ in 0..8 {
            let (dice, far) = (self.random(), self.random());
            let place = if dice < 0.50 {
                (s + HIDDEN + 60.0 + far * 420.0, -1.0)
            } else if dice < 0.85 || speed > 17.0 {
                (s + HIDDEN + far * 420.0, 1.0)
            } else {
                // You're dawdling: somebody comes up from behind.
                (s - HIDDEN - far * 150.0, 1.0)
            };
            let room = self
                .others
                .iter()
                .filter(|o| o.way == place.1)
                .map(|o| (o.s - place.0).abs())
                .fold(1e9, f32::min);
            if room > best.0 {
                best = (room, place);
            }
        }
        best.1
    }

    fn somebody(&mut self, road: &Road, s: f32, way: f32) -> Other {
        let mut likes = 17.0 + 7.0 * self.random();
        let looks = (self.random() * 65_536.0) as u32;
        if camper(looks) {
            // In no hurry.
            likes *= 0.78;
        }
        let mut other = Other {
            car: Car::new(Vec3::ZERO, Vec3::NEG_Z, Vec3::Y),
            before: Car::new(Vec3::ZERO, Vec3::NEG_Z, Vec3::Y),
            s,
            way,
            likes,
            looks,
            real: false,
            horn: false,
            shaken: 0.0,
            input: Input::default(),
            life: self.seed,
            lateral: LANE * way,
            speed: likes,
            stuck: 0.0,
            patience: 1.0 + 3.0 * self.random(),
            round: 0.0,
            lets_by: 0.0,
            answers: 0.0,
        };
        other.glide(road, 0.0);
        other.before = other.car;
        other
    }

    /// You hoot. Whoever is in front goes over to the edge and slows down to let you by; anybody
    /// else hoots back.
    pub fn hoot(&mut self, you: &Car) {
        for other in self.others.iter_mut().filter(|o| o.real) {
            let to = other.car.pos - you.pos;
            if to.length() > 60.0 || other.lets_by > 0.0 || other.answers > 0.0 {
                continue;
            }
            let same_way = other.car.forward().dot(you.forward()) > 0.5;
            if same_way && to.dot(you.forward()) > 0.0 && other.shaken == 0.0 {
                other.lets_by = 7.0;
            } else {
                other.answers = 0.8;
            }
        }
    }

    /// One step of [`STEP`] seconds, for everybody but you; and you too, if you touch one.
    pub fn step(&mut self, you: &mut Car, road: &Road, ground: &impl Ground) {
        self.tick += 1;
        let (your_s, your_lateral) = road.nearest(you.pos.x, you.pos.z);
        let mut seen = [Seen {
            s: 1e9,
            lateral: 0.0,
            speed: 0.0,
        }; COUNT + 1];
        for (seen, other) in seen.iter_mut().zip(&self.others) {
            *seen = Seen {
                s: other.s,
                lateral: other.lateral,
                speed: other.along(road),
            };
        }
        seen[COUNT] = Seen {
            s: your_s,
            lateral: your_lateral,
            speed: you.vel.dot(road.at(your_s).fwd),
        };

        for i in 0..self.others.len() {
            let off = self.others[i].s - your_s;
            let wreck = self.others[i].stuck > 20.0;
            if off > 950.0 || off < -HIDDEN - 170.0 || wreck && off.abs() > HIDDEN {
                let (s, way) = self.place(your_s, you.speed());
                self.others[i] = self.somebody(road, s, way);
                continue;
            }
            let think = (self.tick + i).is_multiple_of(6);
            let other = &mut self.others[i];
            other.before = other.car;
            if think {
                other.decide(road, &seen, i);
            }
            let near = off.abs() < REAL + if other.real { 40.0 } else { 0.0 };
            if near || other.real && !other.settled(road) {
                other.real = true;
                other.shaken = (other.shaken - STEP).max(0.0);
                other.car.step(&other.input, ground);
                let (s, lateral) = road.nearest(other.car.pos.x, other.car.pos.z);
                (other.s, other.lateral) = (s, lateral);
                other.speed = other.car.speed();
                car::bump(you, &mut other.car);
            } else {
                other.real = false;
                other.glide(road, STEP);
            }
        }
        // They bump into each other as well.
        for i in 1..self.others.len() {
            let (before, rest) = self.others.split_at_mut(i);
            let me = &mut rest[0];
            for other in before.iter_mut().filter(|o| o.real && me.real) {
                car::bump(&mut other.car, &mut me.car);
            }
        }
        for other in &mut self.others {
            if other.car.thump > 2.0 {
                other.shaken = other.shaken.max(other.car.thump.min(8.0) * 0.4 + 0.8);
            }
        }
    }

    /// How fast somebody in the right lane at `s`, going at `v`, may go without running into the
    /// car in front.
    pub fn pace(&self, s: f32, v: f32) -> f32 {
        self.others
            .iter()
            .filter(|o| o.lateral > 0.0 && (0.0..150.0).contains(&(o.s - s)))
            .map(|o| {
                let theirs = (o.speed * o.way).max(0.0);
                (theirs * theirs + 7.0 * (o.s - s - 8.0 - 0.6 * v).max(0.0)).sqrt()
            })
            .fold(f32::MAX, f32::min)
    }

    /// The nearest that has real physics, for its noise.
    pub fn nearest(&self, to: Vec3) -> Option<&Other> {
        self.others.iter().filter(|o| o.real).min_by(|a, b| {
            a.car
                .pos
                .distance_squared(to)
                .total_cmp(&b.car.pos.distance_squared(to))
        })
    }
}

impl Other {
    fn along(&self, road: &Road) -> f32 {
        if self.real {
            self.car.vel.dot(road.at(self.s).fwd)
        } else {
            self.speed * self.way
        }
    }

    /// Back in the lane, pointing the right way: fit to glide on out of sight.
    fn settled(&self, road: &Road) -> bool {
        let f = road.at(self.s);
        (self.lateral - LANE * self.way).abs() < 0.8
            && self.car.forward().dot(f.fwd) * self.way > 0.98
            && self.shaken == 0.0
    }

    /// Along the lane without any physics.
    fn glide(&mut self, road: &Road, dt: f32) {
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
    fn decide(&mut self, road: &Road, seen: &[Seen], me: usize) {
        const EVERY: f32 = STEP * 6.0;
        let v = self.speed.max(0.0);
        // Bends set the pace.
        // Slower in the rain.
        let storm = road.storm(self.s + 40.0 * self.way);
        let mut pace = self.likes * (1.0 - 0.2 * storm);
        for k in 0..12 {
            let d = k as f32 * 8.0;
            let bend = road.at(self.s + d * self.way).curvature.abs().max(1e-5);
            pace = pace.min((3.2 * (1.0 - 0.3 * storm) / bend + 2.0 * 2.2 * d).sqrt());
        }
        let mut lane = LANE * self.way;
        self.answers = (self.answers - EVERY).max(0.0);
        self.horn = self.answers > 0.0 && self.answers < 0.3;
        self.lets_by = (self.lets_by - EVERY).max(0.0);
        if self.lets_by > 0.0 {
            lane += 0.9 * self.way;
            pace = pace.min(self.likes * 0.6);
        }
        self.round = (self.round - EVERY).max(0.0);
        let round = self.round > 0.0;
        if round {
            lane = -LANE * self.way;
            pace = pace.min(8.0);
        }
        // Is the other lane free for as long as going round somebody takes?
        let free = seen.iter().enumerate().all(|(i, seen)| {
            let gap = (seen.s - self.s) * self.way;
            i == me || seen.lateral * self.way > 0.0 || !(-15.0..170.0).contains(&gap)
        });
        for (i, seen) in seen.iter().enumerate() {
            let gap = (seen.s - self.s) * self.way;
            let aside = (seen.lateral - self.lateral).abs();
            if i == me || !(0.0..130.0).contains(&gap) || aside > 2.0 {
                continue;
            }
            let theirs = seen.speed * self.way;
            if round && theirs.abs() < 1.0 && gap < 25.0 {
                // Creeps out past it.
                pace = pace.min(3.5);
                continue;
            }
            // Room to steer round whoever stands still.
            let keep = if theirs < 1.0 { 12.0 } else { 7.5 };
            let room = (gap - keep - 0.5 * v).max(0.0);
            // Slow enough to stop behind them, or to fall in with them.
            pace = pace.min((theirs.max(0.0).powi(2) + 2.0 * 3.5 * room).sqrt());
            let meet = gap / (v - theirs).max(0.1);
            if theirs < -2.0 && meet < 3.2 {
                // Coming at me, in my lane: over to the edge, brakes and horn.
                lane += 1.5 * self.way;
                self.horn = true;
                pace = pace.min(v * 0.6);
            } else if theirs < 1.0 && gap < 17.0 && v < 1.5 {
                // Standing in my way.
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
        }

        if !self.real {
            self.input = Input {
                throttle: pace.max(1.1),
                ..Input::default()
            };
            return;
        }
        if self.shaken > 0.0 {
            self.input = Input {
                brake: 1.0,
                ..Input::default()
            };
            return;
        }
        let look = if round { 4.5 + v * 0.3 } else { 5.0 + v * 0.55 };
        let ahead = road.at(self.s + look * self.way);
        self.input = car::follow(&self.car, ahead.pos + ahead.right * lane, pace);
        if pace < 0.5 {
            self.input = Input {
                throttle: 0.0,
                brake: if v > 0.3 { 0.6 } else { 0.0 },
                ..self.input
            };
        }
        self.stuck = if v < 0.8 && pace > 3.0 {
            self.stuck + EVERY
        } else {
            0.0
        };
    }
}
