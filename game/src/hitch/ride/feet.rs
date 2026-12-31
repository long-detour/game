//! How they get about: round your car, over a rail, past a tree, and out of the way of every car.

use super::{
    Does, Hiker, Says, WARY,
    seen::{LONG, Seen, WIDE},
    turn_to, yaw_of,
};
use bevy::math::{Vec2, Vec3};
use road::Road;

impl Hiker {
    /// There, on the ground, and round your car. True on arrival.
    pub(super) fn walk(&mut self, road: &Road, you: &Seen, to: Vec3, dt: f32) -> bool {
        let far = (to - self.at).with_y(0.0).length();
        if far < 0.06 {
            self.fast = 0.0;
            return true;
        }
        let way = (you.round(self.at, to) - self.at).with_y(0.0);
        let next = way.length().max(0.01);
        let wanted = if far > 4.0 { 2.6 } else { 1.5 };
        self.fast += (wanted - self.fast) * (dt * 5.0).min(1.0);
        self.go(road, way / next * (self.fast * dt).min(next), dt);
        false
    }

    /// Round what stands there, and over a rail: says how high they step.
    fn past(&mut self, road: &Road) -> f32 {
        let mut near = Vec::new();
        road.solids_near(self.at.x, self.at.z, 0.9, &mut near);
        let mut over = 0.0f32;
        for solid in near {
            let flat = Vec2::new(self.at.x, self.at.z);
            let gap = solid.distance(flat);
            if solid.a.distance(solid.b) > 0.1 {
                over = over.max(0.6 * (1.0 - gap.max(0.0) / 0.9));
            } else if gap < 0.35 {
                // Aside as well as back, so that nobody stands in front of a tree for ever.
                let out = (flat - solid.nearest(flat)).normalize_or(Vec2::X);
                let out = (out + 0.4 * out.perp()) * (0.35 - gap);
                self.at += Vec3::new(out.x, 0.0, out.y);
            }
        }
        over
    }

    pub(super) fn go(&mut self, road: &Road, by: Vec3, dt: f32) {
        self.at += by;
        let over = self.past(road);
        self.at.y = road.height(self.at.x, self.at.z) + over;
        self.step += by.length() / (1.1 + 0.25 * self.fast);
        self.yaw = turn_to(self.yaw, yaw_of(by), 9.0 * dt);
    }

    /// You, on foot, or `None` in your car. Before `live`, each time.
    pub fn meet(&mut self, road: &Road, walker: Option<Vec3>, dt: f32) {
        self.says = None;
        self.walker = walker;
        let Some(you) = walker.filter(|_| !self.aboard()) else {
            return;
        };
        let way = (self.at - you).with_y(0.0);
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
        // A step back from whoever comes too near.
        if far < 0.75 && !self.by_the_fire() {
            self.at += way.normalize_or(Vec3::X) * (0.75 - far).min(2.0 * dt);
            self.at.y = road.height(self.at.x, self.at.z);
        }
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
}
