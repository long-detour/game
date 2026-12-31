//! How anybody gets about: round cars, over a rail, past a tree, and out of the way of what drives.

use super::seen::{LONG, Seen, WIDE};
use bevy::math::{Quat, Vec2, Vec3};
use road::Road;
use std::f32::consts::{PI, TAU};

/// Seconds they stay where they jumped aside.
const WARY: f32 = 1.2;

/// Radians to the left of -Z, to look that way.
pub fn yaw_of(way: Vec3) -> f32 {
    (-way.x).atan2(-way.z)
}

/// Somebody on foot.
#[derive(Clone, Copy, Debug, Default)]
pub struct Feet {
    pub at: Vec3,
    /// Which way they look, radians to the left of -Z.
    pub yaw: f32,
    /// Metres a second, and how many double steps they've made.
    pub fast: f32,
    pub step: f32,
    /// Seconds until they trust the road again.
    pub wary: f32,
}

impl Feet {
    /// Turns towards `yaw`, by at most so many radians.
    pub fn turn(&mut self, yaw: f32, most: f32) {
        let by = (yaw - self.yaw + PI).rem_euclid(TAU) - PI;
        self.yaw += by.clamp(-most, most);
    }

    pub fn stance(&self) -> (Vec3, Quat) {
        (self.at, Quat::from_rotation_y(self.yaw))
    }

    /// Whether they've just jumped aside, and only watch.
    pub fn watches(&mut self, dt: f32) -> bool {
        self.wary -= dt;
        if self.wary > 0.0 && self.wary < WARY - 2.0 * dt {
            self.fast = 0.0;
        }
        self.wary > 0.0
    }

    /// There, on the ground, and round cars that stand in the way. True on arrival.
    pub fn walk(&mut self, road: &Road, cars: &[Seen], to: Vec3, dt: f32) -> bool {
        let far = (to - self.at).with_y(0.0).length();
        self.walk_at(road, cars, to, if far > 4.0 { 2.6 } else { 1.5 }, dt)
    }

    /// The same at so many metres a second.
    pub fn walk_at(&mut self, road: &Road, cars: &[Seen], to: Vec3, fast: f32, dt: f32) -> bool {
        let far = (to - self.at).with_y(0.0).length();
        if far < 0.06 {
            self.fast = 0.0;
            return true;
        }
        let round = cars.iter().map(|car| car.round(self.at, to));
        let next = round.into_iter().find(|p| *p != to).unwrap_or(to);
        let way = (next - self.at).with_y(0.0);
        let near = way.length().max(0.01);
        self.fast += (fast - self.fast) * (dt * 5.0).min(1.0);
        self.go(road, way / near * (self.fast * dt).min(near), dt);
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
            if solid.a.distance(solid.b) > 0.1 && !solid.wall {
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

    fn go(&mut self, road: &Road, by: Vec3, dt: f32) {
        self.at += by;
        let over = self.past(road);
        self.at.y = road.height(self.at.x, self.at.z) + over;
        self.step += by.length() / (1.1 + 0.25 * self.fast);
        self.turn(yaw_of(by), 9.0 * dt);
    }

    /// A step back from whoever comes too near.
    pub fn room(&mut self, road: &Road, from: Vec3, dt: f32) {
        let way = (self.at - from).with_y(0.0);
        let far = way.length();
        if far < 0.75 {
            self.at += way.normalize_or(Vec3::X) * (0.75 - far).min(2.0 * dt);
            self.at.y = road.height(self.at.x, self.at.z);
        }
    }

    /// Out of the way of a car, in good time. Nobody is ever run over.
    pub fn mind(&mut self, road: &Road, car: &Seen, dt: f32) {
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
