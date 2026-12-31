//! The others on the road. Near you each is a real [`Car`] with a driver who keeps to the right,
//! brakes for bends and for whoever is in front, and swerves and hoots if you come at them. Far
//! away they glide along their lane, which costs next to nothing. No engine and no screen.
//!
//! They only ask the road where it goes, so a new mile has traffic by itself.

mod driver;
mod kind;

use car::{Car, Ground, Input, STEP};
use glam::Vec3;
use kind::{Help, Trouble};
use road::Road;
use wreck::Wreck;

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
    /// Stops for you after a crash.
    help: Option<Help>,
    /// What its metal has taken, following a second or two behind.
    taken: f32,
}

#[derive(Clone)]
pub struct Traffic {
    pub others: Vec<Other>,
    /// The cage of each, in the same order.
    pub wrecks: Vec<Wreck>,
    /// Somebody who walks about: they brake and hoot for them as for a car.
    pub afoot: Option<Vec3>,
    seed: u32,
    tick: usize,
    trouble: Trouble,
}

/// Somebody or something on the road, as a driver sees it.
#[derive(Clone, Copy)]
struct Seen {
    s: f32,
    lateral: f32,
    /// Along the road, m/s, the way `s` grows.
    speed: f32,
}

/// How fast to go behind somebody who does `theirs`, with `room` metres to spare.
/// Too close, it's a little slower than they are, or one would stay there.
fn behind(theirs: f32, room: f32) -> f32 {
    if room < 0.0 {
        return (theirs + 0.25 * room).max(0.0);
    }
    (theirs * theirs + 7.0 * room).sqrt()
}

impl Traffic {
    /// Everybody in their place around somebody at `s`, with a car `first` metres in front.
    pub fn new(road: &Road, s: f32, first: f32, seed: u32) -> Self {
        let mut traffic = Self {
            others: vec![],
            wrecks: vec![Wreck::new(); COUNT],
            afoot: None,
            seed,
            tick: 0,
            trouble: Trouble::default(),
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

    /// The first of them stands in your lane at `s`, shaken, and stays there.
    pub fn stands(&mut self, road: &Road, s: f32) {
        let other = &mut self.others[0];
        (other.s, other.way, other.speed) = (s, 1.0, 0.0);
        other.lateral = LANE;
        other.glide(road, 0.0);
        other.before = other.car;
        other.real = true;
        other.shaken = 60.0;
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
            help: None,
            taken: 0.0,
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

    /// Where everybody is: the others, you in your car, and you on foot.
    fn look(
        &self,
        road: &Road,
        you: &Car,
        (your_s, your_lateral): (f32, f32),
    ) -> [Seen; COUNT + 2] {
        let mut seen = [Seen {
            s: 1e9,
            lateral: 0.0,
            speed: 0.0,
        }; COUNT + 2];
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

        if let Some(at) = self.afoot {
            let (s, lateral) = road.nearest(at.x, at.z);
            seen[COUNT + 1] = Seen {
                s,
                lateral,
                speed: 0.0,
            };
        }
        seen
    }

    /// One step of [`STEP`] seconds, for everybody but you; and you too, if you touch one.
    pub fn step(&mut self, you: (&mut Car, &mut Wreck), road: &Road, ground: &impl Ground) {
        let (you, your_wreck) = you;
        self.tick += 1;
        let (your_s, your_lateral) = road.nearest(you.pos.x, you.pos.z);
        let seen = self.look(road, you, (your_s, your_lateral));

        self.be_kind(you, your_wreck, your_s);
        for i in 0..self.others.len() {
            let off = self.others[i].s - your_s;
            let stuck = self.others[i].stuck > 20.0;
            if off > 950.0 || off < -HIDDEN - 170.0 || stuck && off.abs() > HIDDEN {
                let (s, way) = self.place(your_s, you.speed());
                self.others[i] = self.somebody(road, s, way);
                self.wrecks[i] = Wreck::new();
                continue;
            }
            let think = (self.tick + i).is_multiple_of(6);
            let (other, wreck) = (&mut self.others[i], &mut self.wrecks[i]);
            other.before = other.car;
            if think {
                other.decide(road, &seen, i);
            }
            let near = off.abs() < REAL + if other.real { 40.0 } else { 0.0 };
            if near || other.real && !other.settled(road) {
                other.real = true;
                other.shaken = (other.shaken - STEP).max(0.0);
                other.car.step_bending(&other.input, ground, wreck);
                let (s, lateral) = road.nearest(other.car.pos.x, other.car.pos.z);
                (other.s, other.lateral) = (s, lateral);
                other.speed = other.car.speed();
                car::crash((you, your_wreck), (&mut other.car, wreck));
            } else {
                other.real = false;
                other.glide(road, STEP);
            }
        }
        self.meet();
        for (other, wreck) in self.others.iter_mut().zip(&self.wrecks) {
            other.stay(wreck);
            if other.car.thump > 2.0 {
                other.shaken = other.shaken.max(other.car.thump.min(8.0) * 0.4 + 0.8);
            }
        }
    }

    /// They run into each other as well.
    fn meet(&mut self) {
        for i in 1..self.others.len() {
            let (before, rest) = self.others.split_at_mut(i);
            let (wrecks, rest_wrecks) = self.wrecks.split_at_mut(i);
            let me = &mut rest[0];
            for (other, wreck) in before.iter_mut().zip(wrecks) {
                if other.real && me.real {
                    let mine = (&mut me.car, &mut rest_wrecks[0]);
                    car::crash((&mut other.car, wreck), mine);
                }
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
                behind(theirs, o.s - s - 8.0 - 0.6 * v)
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
