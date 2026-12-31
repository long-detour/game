//! What a hitchhiker does: waits, comes to the car, rides along, gets out, and keeps out of the way
//! of every car. Nothing here draws.

use crate::{
    camp,
    person::{
        feet::{Feet, yaw_of},
        seen::Seen,
    },
    storm::chance,
};
use bevy::math::{EulerRot, Quat, Vec3};
use road::{HALF_WIDTH, MILE, Road};

/// Metres of road for each of them.
const APART: f32 = 1500.0;
/// Metres right of the road's middle where they stand.
const ASIDE: f32 = HALF_WIDTH + 1.2;
/// You've stopped for them if you stand this near, metres.
const NEAR: f32 = 16.0;
/// Seconds you have to stand before they believe it.
const STANDS: f32 = 0.5;
/// Metres they ride at least.
const RIDE: f32 = 900.0;
/// The door on the passenger's side, and the seat, in the car. The feet are at a body's 0.
const DOOR: Vec3 = Vec3::new(1.22, 0.0, 0.25);
pub const SEAT: Vec3 = Vec3::new(0.33, -0.51, 0.02);
/// Seconds to get in or out.
const CLIMB: f32 = 0.9;
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Does {
    Waits,
    /// Walks to the door.
    Comes,
    /// So many seconds into it.
    GetsIn(f32),
    Rides,
    GetsOut(f32),
    /// Has arrived, and sees you off.
    Stays,
}

/// Something to say; the words are in `people.rs`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Says {
    Hello,
    /// You came up to them on foot.
    Meet,
    /// You came to the fire they sit at.
    Fire,
    /// You drove off without them.
    Hey,
    Chat(usize),
    Fast,
    Crash,
    /// The engine has drowned, and the lake comes in.
    Wet,
    /// It's just up there.
    Soon,
    /// It was back there.
    Past,
    Bye,
}

/// A log by the fire.
#[derive(Clone, Copy, Debug)]
pub struct Camp {
    /// Where one stops for it, along the road.
    s: f32,
    /// The ground below the log, and the fire.
    seat: Vec3,
    fire: Vec3,
}

/// They walk to the camp from so far along the road, metres.
const CAMP_NEAR: f32 = 150.0;

impl Camp {
    fn find(road: &Road, mile: i64) -> Option<Self> {
        let spot = camp::spot(road, mile)?;
        Some(Self {
            s: road.nearest(spot.fire.x, spot.fire.z).0,
            seat: spot.seat(road, 0),
            fire: spot.fire,
        })
    }
}

#[derive(Clone, Debug)]
pub struct Hiker {
    pub who: u32,
    /// Where they stand along the road, and where they'd like to be.
    pub s: f32,
    pub to: f32,
    pub does: Does,
    pub feet: Feet,
    /// What they say now, if anything.
    pub says: Option<Says>,
    home: Vec3,
    /// The campsite, if that's where they want to go.
    pub camp: Option<Camp>,
    /// Seconds you've stood still.
    stood: f32,
    /// Seconds since they last said something, on the ride.
    quiet: f32,
    chats: usize,
    said: [bool; 3],
    /// The car is in the lake.
    afloat: bool,
    /// Where you walk, if you're out of your car, and whether they've greeted you.
    walker: Option<Vec3>,
    met: bool,
    /// They want to get out wherever you stop.
    done: bool,
    /// What the car had taken when they looked last, joules.
    hurt: f32,
}

/// Where along the road the one of stretch `k` would like to stand.
pub fn place(k: i32) -> f32 {
    (k as f32 + 0.15 + 0.5 * chance(k as u32, 71)) * APART
}

/// The next one that is at least `room` metres past `s`.
pub fn next(s: f32, room: f32) -> i32 {
    let k = (s / APART).floor() as i32;
    (k..k + 3).find(|&k| place(k) > s + room).unwrap_or(k + 2)
}

/// Whether there's room for somebody there, and for a car beside them, seen from far enough.
fn suits(road: &Road, s: f32) -> bool {
    let spot = road.beside(s, ASIDE);
    let edge = road.beside(s, HALF_WIDTH);
    let straight = road.at(s - 70.0).fwd.dot(road.at(s + 12.0).fwd) > 0.96;
    let mut solids = Vec::new();
    road.solids_near(spot.x, spot.z, 3.0, &mut solids);
    straight && solids.is_empty() && (spot.y - edge.y).abs() < 0.3
}

impl Hiker {
    /// The one of stretch `k`, if there's a good place.
    pub fn waits(road: &Road, k: i32) -> Option<Self> {
        let s = (0..40)
            .map(|i| place(k) + 12.0 * i as f32)
            .find(|&s| suits(road, s))?;
        let at = road.beside(s, ASIDE);
        // Just after the sign of a mile that's far enough.
        let mile = road.index_at(s + RIDE) + 1;
        let camp = Camp::find(road, mile);
        Some(Self {
            who: k as u32,
            s,
            to: camp.map_or(mile as f32 * MILE + 40.0, |camp| camp.s),
            does: Does::Waits,
            feet: Feet {
                at,
                yaw: yaw_of(-road.at(s).fwd),
                ..Feet::default()
            },
            says: None,
            home: at,
            camp,
            stood: 0.0,
            quiet: 0.0,
            chats: 0,
            said: [false; 3],
            afloat: false,
            walker: None,
            met: false,
            done: false,
            hurt: 0.0,
        })
    }

    /// Whoever is asked for, in the middle of something: `--hitch`.
    pub fn for_picture(road: &Road, s: f32, who: u32, does: u32) -> Option<Self> {
        let mut one = (0..9).find_map(|k| Self::waits(road, k))?;
        one.feet.at = road.beside(s, ASIDE);
        (one.who, one.s, one.home) = (who, s, one.feet.at);
        one.feet.yaw = yaw_of(-road.at(s).fwd);
        one.does =
            [Does::Waits, Does::Rides, Does::Stays, Does::GetsIn(CLIMB)][does.min(3) as usize];
        one.camp = Camp::find(road, road.index_at(s)).filter(|_| does == 4);
        if let Some(camp) = one.camp {
            (one.does, one.feet.at, one.home) = (Does::Stays, camp.seat, camp.seat);
            one.feet.yaw = yaw_of(camp.fire - camp.seat);
        }
        Some(one)
    }

    pub fn aboard(&self) -> bool {
        matches!(self.does, Does::GetsIn(_) | Does::Rides | Does::GetsOut(_))
    }

    /// Whether they've just opened the door, from outside or from within.
    pub fn at_door(&self, was_aboard: bool) -> bool {
        self.aboard() && !was_aboard || self.does == Does::GetsOut(0.0)
    }

    /// Whether they sit by the fire.
    pub fn by_the_fire(&self) -> bool {
        self.does == Does::Stays && self.camp.is_some() && self.feet.fast == 0.0
    }

    /// How far into the seat they are, 0 to 1.
    pub fn seated(&self) -> f32 {
        match self.does {
            Does::GetsIn(t) => (t / CLIMB).min(1.0),
            Does::Rides => 1.0,
            Does::GetsOut(t) => 1.0 - (t / CLIMB).min(1.0),
            _ => 0.0,
        }
    }

    fn say(&mut self, what: Says) {
        self.says = Some(what);
        self.quiet = 0.0;
    }

    /// `taken` is what your car's metal has taken, in joules, and `s` where it is on the road.
    pub fn live(&mut self, road: &Road, you: &Seen, (s, taken): (f32, f32), dt: f32) {
        let watches = self.feet.watches(dt);
        let speed = you.going.length();
        self.stood = if speed < 0.4 { self.stood + dt } else { 0.0 };
        let stands = self.stood > STANDS && !self.afloat && (you.turned * Vec3::Y).y > 0.7;
        match self.does {
            // Something drives by.
            Does::Waits | Does::Comes | Does::Stays if watches => {
                self.feet.turn(yaw_of(you.at - self.feet.at), 4.0 * dt);
            }
            Does::Waits => {
                self.feet.walk(road, &[*you], self.home, dt);
                if self.feet.fast == 0.0 {
                    let to = you.at - self.feet.at;
                    let back = match self.walker.filter(|you| you.distance(self.feet.at) < 6.0) {
                        Some(you) => yaw_of(you - self.feet.at),
                        None => yaw_of(-road.at(self.s).fwd),
                    };
                    self.feet.turn(back, 2.5 * dt);
                    if stands && self.walker.is_none() && to.length() < NEAR {
                        self.does = Does::Comes;
                        self.hurt = taken;
                    }
                }
            }
            Does::Comes => {
                if speed > 1.5 || you.at.distance(self.feet.at) > NEAR + 8.0 {
                    self.does = Does::Waits;
                    self.say(Says::Hey);
                } else if self
                    .feet
                    .walk(road, &[*you], you.at + you.turned * DOOR, dt)
                    && self.walker.is_none()
                {
                    self.does = Does::GetsIn(0.0);
                }
            }
            Does::GetsIn(t) if t < CLIMB => self.does = Does::GetsIn(t + dt),
            Does::GetsIn(_) => {
                self.does = Does::Rides;
                self.hurt = taken;
                self.say(Says::Hello);
            }
            Does::Rides => self.ride(s, speed, taken, stands, dt),
            Does::GetsOut(t) if t < CLIMB => {
                self.does = Does::GetsOut(t + dt);
                self.feet.at = you.at + you.turned * DOOR;
                self.feet.yaw = yaw_of(you.turned * Vec3::NEG_Z);
            }
            Does::GetsOut(_) => self.arrive(road, you, s),
            Does::Stays => {
                self.feet.walk(road, &[*you], self.home, dt);
                if self.feet.fast == 0.0 {
                    let to = self.camp.map_or(you.at, |camp| camp.fire);
                    self.feet.turn(yaw_of(to - self.feet.at), 3.0 * dt);
                }
            }
        }
    }

    /// Out of the car, and off to a place to stand.
    fn arrive(&mut self, road: &Road, you: &Seen, s: f32) {
        self.does = Does::Stays;
        self.s = s;
        self.met = false;
        if let Some(camp) = self.camp.filter(|camp| (camp.s - s).abs() < CAMP_NEAR) {
            self.home = camp.seat;
            return;
        }
        self.camp = None;
        // At the edge, on whichever side the door is; out in the fields, a few steps off.
        let (_, side) = road.nearest(self.feet.at.x, self.feet.at.z);
        self.home = if side.abs() < 9.0 {
            road.beside(s, side.signum() * side.abs().max(ASIDE + 0.5))
        } else {
            self.feet.at + (you.turned * Vec3::X).with_y(0.0) * 1.8
        };
    }

    /// You, on foot, or `None` in your car. Before `live`, each time.
    pub fn meet(&mut self, road: &Road, walker: Option<Vec3>, dt: f32) {
        self.says = None;
        self.walker = walker;
        let Some(you) = walker.filter(|_| !self.aboard()) else {
            return;
        };
        let way = (self.feet.at - you).with_y(0.0);
        let far = way.length();
        let hello = match self.does {
            Does::Waits => Some(Says::Meet),
            Does::Stays if self.by_the_fire() => Some(Says::Fire),
            _ => None,
        };
        if let Some(hello) = hello
            && far < 3.5
            && !std::mem::replace(&mut self.met, true)
        {
            self.say(hello);
        }
        // By the fire there's time to talk.
        if far < 4.0 && self.by_the_fire() {
            self.quiet += dt;
            if self.quiet > 14.0 {
                self.chats += 1;
                self.say(Says::Chat(self.chats - 1));
            }
        }
        if !self.by_the_fire() {
            self.feet.room(road, you, dt);
        }
    }

    /// Out of the way of a car.
    pub fn mind(&mut self, road: &Road, car: &Seen, dt: f32) {
        if !self.aboard() {
            self.feet.mind(road, car, dt);
        }
    }

    /// Your car is in the water, and maybe its engine is off for good. After `meet`, each time.
    pub fn float(&mut self, afloat: bool, drowned: bool) {
        self.afloat = afloat;
        let news = drowned && self.aboard() && !self.done;
        if news {
            self.done = true;
            self.say(Says::Wet);
        }
    }

    fn ride(&mut self, s: f32, speed: f32, taken: f32, stands: bool, dt: f32) {
        self.quiet += dt;
        let left = self.to - s;
        if taken > self.hurt + 6000.0 {
            self.done = true;
            self.say(Says::Crash);
        }
        // A whole car again counts from nothing.
        self.hurt = taken;
        if (self.done || left < 60.0) && stands {
            self.does = Does::GetsOut(0.0);
            self.say(Says::Bye);
            return;
        }
        let mut once = |i: usize, now: bool| now && !std::mem::replace(&mut self.said[i], true);
        if once(0, left < 260.0) {
            self.say(Says::Soon);
        } else if once(1, left < -120.0) {
            self.done = true;
            self.say(Says::Past);
        } else if self.quiet > 7.0 && once(2, speed > 38.0) {
            self.say(Says::Fast);
        } else if self.quiet > 22.0 && left > 300.0 && !self.done && speed > 5.0 {
            self.chats += 1;
            self.say(Says::Chat(self.chats - 1));
        }
    }

    /// Where to draw them: on their feet, or in the seat of your car.
    pub fn stance(&self, you: &Seen) -> (Vec3, Quat) {
        let foot = self.feet.stance();
        let seated = self.seated();
        if seated == 0.0 {
            return foot;
        }
        let t = seated * seated * (3.0 - 2.0 * seated);
        let seat = (you.at + you.turned * SEAT, you.turned);
        (foot.0.lerp(seat.0, t), foot.1.slerp(seat.1, t))
    }

    /// Radians to the left, and up, to look at a place.
    pub fn looks(&self, turned: Quat, eyes: Vec3, at: Vec3) -> (f32, f32) {
        let way = turned.inverse() * (at - eyes);
        let (yaw, pitch, _) = Quat::from_rotation_arc(Vec3::NEG_Z, way.normalize_or(Vec3::NEG_Z))
            .to_euler(EulerRot::YXZ);
        (yaw, pitch)
    }
}

#[cfg(test)]
mod tests;
