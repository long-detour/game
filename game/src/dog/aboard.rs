//! With you in the rowing boat: along the jetty, a hop onto the bow, and out where you land.

use super::does::{DEEP, Does, Dog};
use crate::{
    person::{feet::yaw_of, seen::Seen},
    walk::Jetty,
};
use bevy::math::{Quat, Vec3};
use road::Road;

/// The rowing boat.
#[derive(Clone, Copy, Debug)]
pub struct Afloat {
    pub at: Vec3,
    pub turned: Quat,
    /// Whether you're in it.
    pub yours: bool,
}

/// What there is at the shore of this mile.
#[derive(Clone, Copy, Debug, Default)]
pub struct Shore {
    pub boat: Option<Afloat>,
    pub jetty: Option<Jetty>,
}

/// Where it sits, in the boat: on the boards at the bow.
const BOW: Vec3 = Vec3::new(0.0, 0.235, -0.98);
/// From so far it hops in, metres, for so many seconds, and so high.
const NEAR: f32 = 3.4;
const HOP: f32 = 0.55;
const HIGH: f32 = 0.45;

fn flat(a: Vec3, b: Vec3) -> f32 {
    (a - b).with_y(0.0).length()
}

impl Shore {
    fn planks(&self, p: Vec3) -> Option<f32> {
        self.jetty.and_then(|jetty| jetty.top(p, 0.0))
    }

    /// How high a dog stands there.
    pub fn footing(&self, road: &Road, p: Vec3) -> f32 {
        let ground = road.height(p.x, p.z);
        self.planks(p).map_or(ground, |planks| planks.max(ground))
    }

    /// How deep it would stand in the water there; less than 0 is dry.
    pub fn deep(&self, road: &Road, p: Vec3) -> f32 {
        let water = road.placed(road.index_of(p.z)).water();
        water.map_or(-1.0, |water| water - self.footing(road, p))
    }

    /// Where to go instead of `to`, if you're on the jetty: it's narrow.
    pub fn leads(&self, you: Vec3, to: Vec3) -> Vec3 {
        let Some(jetty) = self.jetty.filter(|jetty| jetty.top(you, 0.1).is_some()) else {
            return to;
        };
        if (to - jetty.from).dot(jetty.along()) < 0.0 {
            // Off it, on dry land.
            return to;
        }
        let on = jetty.nearest(to);
        if flat(on, you) > 0.9 {
            return on;
        }
        // No room before you: behind you, then.
        jetty.nearest(you - (to - you).with_y(0.0).normalize_or_zero() * 1.2)
    }
}

impl Dog {
    /// What it does about the boat. False if that's nothing.
    pub(super) fn boats(&mut self, road: &Road, car: &Seen, you: Option<Vec3>, dt: f32) -> bool {
        let sails = matches!(self.does, Does::HopsIn(_) | Does::Rows | Does::HopsOut(_));
        let (Some(boat), Some(you)) = (self.shore.boat, you) else {
            if sails {
                // You're back in the car, all at once: so is it.
                self.does = Does::Rides;
            }
            return false;
        };
        match self.does {
            Does::Follows if boat.yours && flat(self.feet.at, boat.at) < NEAR => {
                (self.does, self.hop, self.glad) = (Does::HopsIn(0.0), self.feet.at, 1.0);
            }
            Does::HopsIn(t) if t >= HOP => self.does = Does::Rows,
            Does::HopsIn(t) => self.does = Does::HopsIn(t + dt),
            Does::Rows if !boat.yours => {
                (self.does, self.hop) = (Does::HopsOut(0.0), self.lands(road, you, boat.at));
            }
            Does::HopsOut(t) if t >= HOP => self.goes_along(),
            Does::HopsOut(t) => self.does = Does::HopsOut(t + dt),
            _ if !sails => return false,
            _ => {}
        }
        let (at, turned) = self.stance(car);
        (self.feet.at, self.feet.fast) = (at, 0.0);
        self.feet.yaw = yaw_of(turned * Vec3::NEG_Z);
        true
    }

    /// Beside you, where it's dry.
    fn lands(&self, road: &Road, you: Vec3, boat: Vec3) -> Vec3 {
        let away = (you - boat).with_y(0.0).normalize_or(Vec3::X);
        let spot = |k: u32| {
            let p = self.shore.leads(you, you + away * (0.9 + 0.35 * k as f32));
            p.with_y(self.shore.footing(road, p))
        };
        let dry = |p: &Vec3| self.shore.deep(road, *p) < DEEP;
        (0..8).map(spot).find(dry).unwrap_or(spot(7))
    }

    /// How far it is in the boat, 0 to 1.
    pub fn afloat(&self) -> f32 {
        match self.does {
            Does::HopsIn(t) => (t / HOP).min(1.0),
            Does::Rows => 1.0,
            Does::HopsOut(t) => 1.0 - (t / HOP).min(1.0),
            _ => 0.0,
        }
    }

    /// Where it is, and how it's turned, on the way in or out or at the bow.
    pub(super) fn sails(&self, boat: &Afloat) -> (Vec3, Quat) {
        let share = self.afloat();
        let bow = boat.at + boat.turned * BOW;
        let hops = Vec3::Y * HIGH * 4.0 * share * (1.0 - share);
        let way = if matches!(self.does, Does::HopsOut(_)) {
            self.hop - bow
        } else {
            bow - self.hop
        };
        let leaps = Quat::from_rotation_y(yaw_of(way));
        let turned = leaps.slerp(boat.turned, ((share - 0.6) / 0.4).clamp(0.0, 1.0));
        (self.hop.lerp(bow, share) + hops, turned)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{walk, world::TheRoad};

    const DT: f32 = 1.0 / 60.0;

    #[test]
    fn it_comes_along_in_the_boat() {
        let road = TheRoad::default().0;
        for mile in [0, 3] {
            let (at, ahead) = walk::shore(&road, mile).expect("a boat");
            let jetty = Jetty::to(&road, at, ahead).expect("a jetty");
            let turned = Quat::from_rotation_y(yaw_of(ahead));
            let car = Seen {
                at: jetty.from - ahead * 30.0,
                turned,
                going: Vec3::ZERO,
            };
            let mut dog = Dog::waits(jetty.from - ahead * 3.0);
            (dog.does, dog.yours) = (Does::Follows, true);
            let boat = |at, yours| Some(Afloat { at, turned, yours });
            dog.shore.jetty = Some(jetty);
            let live = |dog: &mut Dog, seconds: f32, you: &dyn Fn(f32) -> Vec3| {
                for i in 0..(seconds / DT) as u32 {
                    dog.live(&road, &car, Some(you(i as f32 * DT)), 0.0, DT);
                    let deep = dog.shore.deep(&road, dog.feet.at);
                    assert!(dog.afloat() > 0.0 || deep < DEEP, "{mile}: it swims");
                }
            };
            // Out on the jetty, and you wait a little at its end.
            dog.shore.boat = boat(at, false);
            let long = jetty.long() - 0.4;
            live(&mut dog, 14.0, &|t| {
                jetty.nearest(jetty.from + jetty.along() * (t * 1.4 - 2.0).min(long))
            });
            assert!(flat(dog.feet.at, at) < NEAR, "{mile}: it stayed behind");
            // In, out on the water, and back again.
            dog.shore.boat = boat(at, true);
            live(&mut dog, 1.0, &|_| at);
            assert_eq!(dog.does, Does::Rows);
            let out = at + ahead * 20.0;
            dog.shore.boat = boat(out, true);
            live(&mut dog, 1.0, &|_| out);
            assert!(flat(dog.feet.at, out) < 1.5);
            dog.shore.boat = boat(at, false);
            live(&mut dog, 1.0, &|_| jetty.step(at));
            assert_eq!(dog.does, Does::Follows);
            // And if you're put back into the car, it's there too.
            dog.does = Does::Rows;
            dog.live(&road, &car, None, 0.0, DT);
            assert_eq!(dog.does, Does::Rides);
        }
    }
}
