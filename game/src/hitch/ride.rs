//! What a hitchhiker does: waits, comes to the car, rides along, gets out, and keeps out of the way
//! of every car. Nothing here draws.

use crate::storm::chance;
use bevy::math::{EulerRot, Quat, Vec3};
use road::{HALF_WIDTH, MILE, Road};
use std::f32::consts::{PI, TAU};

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
/// Seconds they stay where they jumped aside.
const WARY: f32 = 1.2;
/// Seconds to get in or out.
const CLIMB: f32 = 0.9;
/// A car, with a hand's breadth round it: half as wide, its front and its back.
const WIDE: f32 = 1.12;
const LONG: (f32, f32) = (-2.35, 2.45);

/// A car, as somebody on foot sees it.
#[derive(Clone, Copy)]
pub struct Seen {
    pub at: Vec3,
    pub turned: Quat,
    pub going: Vec3,
}

impl Seen {
    fn within(&self, p: Vec3) -> Vec3 {
        self.turned.inverse() * (p - self.at)
    }
}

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
    /// You drove off without them.
    Hey,
    Chat(usize),
    Fast,
    Crash,
    /// It's just up there.
    Soon,
    /// It was back there.
    Past,
    Bye,
}

#[derive(Clone, Debug)]
pub struct Hiker {
    pub who: u32,
    /// Where they stand along the road, and where they'd like to be.
    pub s: f32,
    pub to: f32,
    pub does: Does,
    pub at: Vec3,
    /// Which way they look, radians to the left of -Z.
    pub yaw: f32,
    /// Metres a second on foot, and how many double steps they've made.
    pub fast: f32,
    pub step: f32,
    /// What they say now, if anything.
    pub says: Option<Says>,
    home: Vec3,
    /// Seconds you've stood still.
    stood: f32,
    /// Seconds since they last said something, on the ride.
    quiet: f32,
    chats: usize,
    said: [bool; 3],
    /// They want to get out wherever you stop.
    done: bool,
    /// Seconds until they trust the road again.
    wary: f32,
    /// What the car had taken when they looked last, joules.
    hurt: f32,
}

/// Where along the road the one of stretch `k` would like to stand.
pub fn place(k: i32) -> f32 {
    (k as f32 + 0.15 + 0.5 * chance(k as u32, 71)) * APART
}

/// The next one from `s` on.
pub fn next(s: f32) -> i32 {
    let k = (s / APART).floor() as i32;
    (k..k + 3).find(|&k| place(k) > s + 120.0).unwrap_or(k + 2)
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

fn yaw_of(way: Vec3) -> f32 {
    (-way.x).atan2(-way.z)
}

fn turn_to(from: f32, to: f32, most: f32) -> f32 {
    let by = (to - from + PI).rem_euclid(TAU) - PI;
    from + by.clamp(-most, most)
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
        Some(Self {
            who: k as u32,
            s,
            to: mile as f32 * MILE + 40.0,
            does: Does::Waits,
            at,
            yaw: yaw_of(-road.at(s).fwd),
            fast: 0.0,
            step: 0.0,
            says: None,
            home: at,
            stood: 0.0,
            quiet: 0.0,
            chats: 0,
            said: [false; 3],
            done: false,
            wary: 0.0,
            hurt: 0.0,
        })
    }

    /// Whoever is asked for, in the middle of something: `--hitch`.
    pub fn for_picture(road: &Road, s: f32, who: u32, does: u32) -> Option<Self> {
        let mut one = (0..9).find_map(|k| Self::waits(road, k))?;
        one.at = road.beside(s, ASIDE);
        (one.who, one.s, one.home) = (who, s, one.at);
        one.yaw = yaw_of(-road.at(s).fwd);
        one.does = [Does::Waits, Does::Rides, Does::Stays][does.min(2) as usize];
        Some(one)
    }

    pub fn aboard(&self) -> bool {
        matches!(self.does, Does::GetsIn(_) | Does::Rides | Does::GetsOut(_))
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
        self.says = None;
        self.wary -= dt;
        let speed = you.going.length();
        self.stood = if speed < 0.4 { self.stood + dt } else { 0.0 };
        let stands = self.stood > STANDS && (you.turned * Vec3::Y).y > 0.7;
        match self.does {
            Does::Waits | Does::Comes | Does::Stays if self.wary > 0.0 => {
                // Watches it go by.
                if self.wary < WARY - 2.0 * dt {
                    self.fast = 0.0;
                    self.yaw = turn_to(self.yaw, yaw_of(you.at - self.at), 4.0 * dt);
                }
            }
            Does::Waits => {
                self.walk(road, self.home, dt);
                if self.fast == 0.0 {
                    let to = you.at - self.at;
                    let back = yaw_of(-road.at(self.s).fwd);
                    self.yaw = turn_to(self.yaw, back, 2.5 * dt);
                    if stands && to.length() < NEAR {
                        self.does = Does::Comes;
                        self.hurt = taken;
                    }
                }
            }
            Does::Comes => {
                if speed > 1.5 || you.at.distance(self.at) > NEAR + 8.0 {
                    self.does = Does::Waits;
                    self.say(Says::Hey);
                } else if self.reach_door(road, you, dt) {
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
                self.at = you.at + you.turned * DOOR;
                self.yaw = yaw_of(you.turned * Vec3::NEG_Z);
            }
            Does::GetsOut(_) => {
                self.does = Does::Stays;
                self.s = s;
                // At the edge, on whichever side the door is.
                let (_, side) = road.nearest(self.at.x, self.at.z);
                self.home = road.beside(s, side.signum() * side.abs().max(ASIDE + 0.5));
            }
            Does::Stays => {
                self.walk(road, self.home, dt);
                if self.fast == 0.0 {
                    self.yaw = turn_to(self.yaw, yaw_of(you.at - self.at), 3.0 * dt);
                }
            }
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

    /// Straight there, on the ground. True on arrival.
    fn walk(&mut self, road: &Road, to: Vec3, dt: f32) -> bool {
        let way = (to - self.at).with_y(0.0);
        let far = way.length();
        if far < 0.06 {
            self.fast = 0.0;
            return true;
        }
        let wanted = if far > 4.0 { 2.6 } else { 1.5 };
        self.fast += (wanted - self.fast) * (dt * 5.0).min(1.0);
        self.go(road, way / far * (self.fast * dt).min(far), dt);
        false
    }

    fn go(&mut self, road: &Road, by: Vec3, dt: f32) {
        self.at += by;
        self.at.y = road.height(self.at.x, self.at.z);
        self.step += by.length() / (1.1 + 0.25 * self.fast);
        self.yaw = turn_to(self.yaw, yaw_of(by), 9.0 * dt);
    }

    /// Round the car to the passenger's door. True on arrival.
    fn reach_door(&mut self, road: &Road, you: &Seen, dt: f32) -> bool {
        let p = you.within(self.at);
        let clear = 0.35;
        let end = if p.z < 0.0 {
            LONG.0 - clear
        } else {
            LONG.1 + clear
        };
        let past = p.z < LONG.0 - 0.1 || p.z > LONG.1 + 0.1;
        let next = if p.x > WIDE - 0.05 {
            DOOR
        } else if past {
            Vec3::new(DOOR.x + 0.2, 0.0, end)
        } else {
            Vec3::new(p.x.min(-WIDE - 0.1), 0.0, end)
        };
        let arrived = self.walk(road, you.at + you.turned * next, dt);
        arrived && next == DOOR
    }

    /// Out of the way of a car, in good time. Nobody is ever run over.
    pub fn mind(&mut self, road: &Road, car: &Seen, dt: f32) {
        if self.aboard() {
            return;
        }
        let p = car.within(self.at);
        let going = car.turned.inverse() * car.going;
        let speed = going.with_y(0.0).length();
        if speed > 1.0 && p.length() < 6.0 + speed * 1.6 {
            let ahead = going.with_y(0.0) / speed;
            let on = p.with_y(0.0).dot(ahead);
            let aside = p.with_y(0.0) - ahead * on;
            let room = WIDE + 0.5;
            if on > -3.0 && on < 4.0 + speed * 1.4 && aside.length() < room {
                let out = if aside.length() > 0.05 {
                    aside.normalize()
                } else {
                    Vec3::new(-ahead.z, 0.0, ahead.x)
                };
                (self.fast, self.wary) = (4.6, WARY);
                let out = (car.turned * out).with_y(0.0).normalize_or_zero();
                self.go(road, out * self.fast * dt, dt);
            }
        }
        // And if all else fails, beside it rather than under it.
        let p = car.within(self.at);
        if p.x.abs() < WIDE && p.z > LONG.0 && p.z < LONG.1 {
            let side = if p.x < 0.0 { -WIDE } else { WIDE };
            let out = car.at + car.turned * Vec3::new(side, p.y, p.z);
            self.at = Vec3::new(out.x, road.height(out.x, out.z), out.z);
        }
    }

    /// Where to draw them: on their feet, or in the seat of your car.
    pub fn stance(&self, you: &Seen) -> (Vec3, Quat) {
        let foot = (self.at, Quat::from_rotation_y(self.yaw));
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
