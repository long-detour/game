//! What the dog does: waits at the roadside, comes along with whoever says hello, gets in and out
//! of the car, and keeps out of the way of every other. Nothing here draws.

use super::{
    aboard::Shore,
    home::home,
    seat::{DOOR, JUMP},
};
use crate::person::{
    feet::{Feet, yaw_of},
    seen::Seen,
};
use bevy::math::Vec3;
use road::Road;
use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Does {
    Waits,
    /// Comes along, on its own feet.
    Follows,
    /// So many seconds into it.
    GetsIn(f32),
    Rides,
    GetsOut(f32),
    /// Into the rowing boat, along in it, and out again.
    HopsIn(f32),
    Rows,
    HopsOut(f32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Says {
    /// You came up to it for the first time.
    Hello,
    /// You found it again.
    Again,
    /// You drive off without it.
    Hey,
    Barks,
}

/// So near you say hello to it, metres, and so near it barks at a car that stops.
const MEETS: f32 = 2.3;
const HEARS: f32 = 26.0;
/// Metres: it gives up running after a car that far off, and is somewhere ahead if you're that far
/// past it.
const LOST: f32 = 130.0;
const PAST: f32 = 450.0;
/// As deep as it goes into water, metres.
pub const DEEP: f32 = 0.25;
/// At a gallop, metres a second.
const FAST: f32 = 8.5;

#[derive(Clone, Debug)]
pub struct Dog {
    pub does: Does,
    pub feet: Feet,
    /// Counted in strides: all four feet.
    pub stride: f32,
    pub says: Option<Says>,
    /// Whether it has ever come along.
    pub yours: bool,
    /// How glad it is, 0 to 1, and how out of breath.
    pub glad: f32,
    pub puffs: f32,
    /// Seconds it has stood still.
    pub still: f32,
    /// What's at the shore, and from where or to where it hops.
    pub shore: Shore,
    pub hop: Vec3,
    /// Where you've walked lately, for where there's no straight way.
    trail: VecDeque<Vec3>,
    /// Where you were, and which way you went last.
    before: Option<Vec3>,
    way: Vec3,
    /// Seconds without getting nearer.
    stuck: f32,
    /// It sits before you.
    sat: bool,
    barked: bool,
}

impl Dog {
    pub fn waits(at: Vec3) -> Self {
        Self {
            does: Does::Waits,
            feet: Feet {
                at,
                ..Feet::default()
            },
            stride: 0.0,
            says: None,
            yours: false,
            glad: 0.0,
            puffs: 0.0,
            still: 9.0,
            shore: Shore::default(),
            hop: at,
            trail: VecDeque::new(),
            before: None,
            way: Vec3::NEG_Z,
            stuck: 0.0,
            sat: false,
            barked: false,
        }
    }

    /// `walker` is where you are, if you're out of the car. `s` is where that stands on the road.
    pub fn live(&mut self, road: &Road, car: &Seen, walker: Option<Vec3>, s: f32, dt: f32) {
        self.says = None;
        if self.boats(road, car, walker, dt) {
            return self.rests(dt);
        }
        let was = self.feet.at;
        let watches = self.feet.watches(dt);
        let speed = car.going.length();
        let far = car.at.distance(self.feet.at);
        match self.does {
            Does::Waits | Does::Follows if watches => {
                self.feet.turn(yaw_of(car.at - self.feet.at), 5.0 * dt);
            }
            Does::Waits => {
                self.wait(walker, far, speed);
                let looks = walker.unwrap_or(car.at);
                if looks.distance(self.feet.at) < 40.0 {
                    self.feet.turn(yaw_of(looks - self.feet.at), 2.5 * dt);
                }
                if far > PAST {
                    let here = road.nearest(self.feet.at.x, self.feet.at.z).0;
                    if s > here {
                        let yours = self.yours;
                        *self = Self::waits(home(road, road.index_at(s) + 1));
                        self.yours = yours;
                    }
                }
            }
            Does::Follows => match walker {
                Some(you) => self.follow(road, car, you, dt),
                None => self.come(road, car, (far, speed), dt),
            },
            Does::GetsIn(t) if t >= JUMP => self.does = Does::Rides,
            Does::GetsIn(t) => self.does = Does::GetsIn(t + dt),
            Does::Rides if walker.is_some() && speed < 1.0 => self.does = Does::GetsOut(0.0),
            Does::Rides => {}
            Does::GetsOut(t) if t >= JUMP => self.goes_along(),
            Does::GetsOut(t) => self.does = Does::GetsOut(t + dt),
            Does::HopsIn(_) | Does::Rows | Does::HopsOut(_) => {}
        }
        if self.seated() > 0.0 {
            let (at, _) = self.stance(car);
            self.feet.at = at.with_y(road.height(at.x, at.z));
            self.feet.yaw = yaw_of(car.turned * Vec3::NEG_X);
            self.feet.fast = 0.0;
        } else {
            let deep = self.shore.deep(road, self.feet.at);
            if deep > DEEP && deep > self.shore.deep(road, was) && self.does != Does::Waits {
                // It would rather not.
                self.feet.at = was;
                self.feet.fast = 0.0;
            }
            if self.shore.jetty.is_some() {
                let high = self.shore.footing(road, self.feet.at);
                self.feet.at.y = self.feet.at.y.max(high);
            }
        }
        self.rests(dt);
    }

    /// On its own feet again, after you.
    pub(super) fn goes_along(&mut self) {
        self.does = Does::Follows;
        self.trail.clear();
        (self.before, self.stuck) = (None, 0.0);
    }

    /// How it feels after `dt` seconds more.
    fn rests(&mut self, dt: f32) {
        let fast = self.feet.fast;
        self.stride += fast * dt / (0.62 + 0.17 * fast);
        self.still = if fast > 0.1 { 0.0 } else { self.still + dt };
        let puffs = if fast > 3.5 { dt / 6.0 } else { -dt / 25.0 };
        self.puffs = (self.puffs + puffs).clamp(0.0, 1.0);
        self.glad = (self.glad - dt / 9.0).max(0.0);
    }

    fn wait(&mut self, walker: Option<Vec3>, far: f32, speed: f32) {
        if let Some(you) = walker {
            let near = you.distance(self.feet.at);
            if near < 12.0 {
                self.glad = self.glad.max(1.0 - near / 14.0);
            }
            if near < MEETS {
                self.says = Some(if self.yours { Says::Again } else { Says::Hello });
                (self.does, self.yours, self.glad) = (Does::Follows, true, 1.0);
                self.before = None;
            }
        }
        if far < HEARS && speed < 0.5 && !self.barked {
            self.barked = true;
            self.says = self.says.or(Some(Says::Barks));
        }
        if far > 2.0 * HEARS {
            self.barked = false;
        }
    }

    /// On ahead and to one side of you, where you see it; and where there's no way, after you.
    fn follow(&mut self, road: &Road, car: &Seen, you: Vec3, dt: f32) {
        let went = (you - self.before.unwrap_or(you)).with_y(0.0);
        self.before = Some(you);
        let walks = went.length() > 0.4 * dt && went.length() < 3.0;
        if walks {
            self.way = (self.way + went.normalize() * 4.0 * dt).normalize_or(Vec3::NEG_Z);
        }
        if self
            .trail
            .back()
            .is_none_or(|last| last.distance(you) > 0.6)
        {
            self.trail.push_back(you);
            if self.trail.len() > 60 {
                self.trail.pop_front();
            }
        }
        let near = (you - self.feet.at).with_y(0.0).length();
        if near < 3.2 {
            self.glad = self.glad.max(0.35);
        }
        let side = Vec3::new(-self.way.z, 0.0, self.way.x);
        let before_you = self.shore.leads(you, you + self.way * 1.7 + side * 0.7);
        self.sat = !walks
            && (self.sat && near < 3.0
                || (before_you - self.feet.at).with_y(0.0).length() < 0.4
                || self.stuck > 0.6 && near < 2.6);
        if self.sat {
            // Where you see it, and up at you.
            self.feet.fast = 0.0;
            self.feet.turn(yaw_of(you - self.feet.at), 4.0 * dt);
            self.feet.room(road, you, dt);
            (self.stuck, self.trail) = (0.0, VecDeque::from([you]));
            return;
        }
        let to = match self.trail.front() {
            Some(&crumb) if self.stuck > 0.6 => crumb,
            _ if walks => self.shore.leads(you, you + self.way * 2.6 + side * 1.1),
            _ => before_you,
        };
        let before = self.feet.at;
        let fast = ((to - before).with_y(0.0).length() * 1.6).clamp(1.3, FAST);
        self.feet.walk_at(road, &[*car], to, fast, dt);
        while self
            .trail
            .front()
            .is_some_and(|crumb| (*crumb - self.feet.at).with_y(0.0).length() < 0.45)
        {
            self.trail.pop_front();
        }
        let got = (self.feet.at - before).with_y(0.0).length();
        if got < 0.35 * self.feet.fast * dt {
            self.stuck = (self.stuck + dt).max(if self.stuck > 0.6 { 2.0 } else { 0.0 });
        } else if self.stuck > 0.6 {
            // Along your trail for a while, until there's a straight way again.
            self.stuck = if self.trail.len() < 3 {
                0.0
            } else {
                self.stuck
            };
        } else {
            self.stuck = 0.0;
        }
    }

    /// To the car you're in.
    fn come(&mut self, road: &Road, car: &Seen, (far, speed): (f32, f32), dt: f32) {
        if self.before.take().is_some() {
            self.stuck = 0.0;
        }
        if far > LOST {
            (self.does, self.barked) = (Does::Waits, true);
            self.feet.fast = 0.0;
            return;
        }
        if speed > 3.0 && !self.barked {
            self.barked = true;
            self.says = Some(Says::Hey);
        }
        let door = car.at + car.turned * DOOR;
        let there = self
            .feet
            .walk_at(road, &[*car], door, FAST.min(2.0 + far), dt);
        let upright = (car.turned * Vec3::Y).y > 0.7;
        if there || (door - self.feet.at).with_y(0.0).length() < 0.5 {
            self.feet.turn(yaw_of(car.at - self.feet.at), 9.0 * dt);
            if speed < 1.0 && upright {
                (self.does, self.barked, self.glad) = (Does::GetsIn(0.0), false, 1.0);
            }
        }
    }

    pub fn mind(&mut self, road: &Road, car: &Seen, dt: f32) {
        if self.seated() + self.afloat() == 0.0 {
            self.feet.mind(road, car, dt);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::TheRoad;
    use bevy::math::Quat;

    const DT: f32 = 1.0 / 60.0;

    fn at(road: &Road, s: f32, lateral: f32) -> Vec3 {
        let p = road.beside(s, lateral);
        p.with_y(road.height(p.x, p.z))
    }

    fn car(road: &Road, s: f32) -> Seen {
        Seen {
            at: at(road, s, 1.5),
            turned: Quat::from_rotation_y(yaw_of(road.at(s).fwd)),
            going: Vec3::ZERO,
        }
    }

    #[test]
    fn it_waits_at_the_view_and_comes_along() {
        let road = TheRoad::default().0;
        let here = home(&road, 0);
        assert!((800.0..920.0).contains(&road.nearest(here.x, here.z).0));
        let car = car(&road, 1900.0);
        let mut you = at(&road, 1920.0, 0.0);
        let mut dog = Dog::waits(at(&road, 1921.0, 0.5));
        dog.live(&road, &car, Some(you), 1900.0, DT);
        assert_eq!(dog.says, Some(Says::Hello));
        // Thirty metres at a walk.
        for i in 0..720 {
            you = at(&road, 1920.0 + i as f32 * 2.5 * DT, 0.0);
            dog.live(&road, &car, Some(you), 1900.0, DT);
            assert!(dog.feet.at.distance(you) < 6.0, "{i}: lost");
        }
        // You stop: it comes round to where you see it.
        for _ in 0..180 {
            dog.live(&road, &car, Some(you), 1900.0, DT);
        }
        let ahead = (dog.feet.at - you).dot(road.at(1950.0).fwd);
        assert!(dog.sat && ahead > 0.8, "{ahead} m ahead of you");
        // You get in.
        for _ in 0..1200 {
            dog.live(&road, &car, None, 1900.0, DT);
            dog.mind(&road, &car, DT);
        }
        assert_eq!(dog.does, Does::Rides);
        // And out again.
        for _ in 0..60 {
            dog.live(&road, &car, Some(you), 1900.0, DT);
        }
        assert_eq!(dog.does, Does::Follows);
    }

    #[test]
    fn left_behind_it_is_somewhere_ahead() {
        let road = TheRoad::default().0;
        let mut dog = Dog::waits(at(&road, 1900.0, 5.0));
        (dog.does, dog.yours) = (Does::Follows, true);
        let mut called = false;
        for i in 0..2400 {
            let s = 1905.0 + i as f32 * 20.0 * DT;
            let mut car = car(&road, s);
            car.going = road.at(s).fwd * 20.0;
            dog.live(&road, &car, None, s, DT);
            dog.mind(&road, &car, DT);
            called |= dog.says == Some(Says::Hey);
        }
        assert!(called, "it said nothing");
        assert_eq!(dog.does, Does::Waits);
        let now = road.nearest(dog.feet.at.x, dog.feet.at.z).0;
        assert!(now > 2705.0, "it's at {now}");
    }

    #[test]
    fn it_doesnt_swim() {
        let road = TheRoad::default().0;
        let car = car(&road, 890.0);
        let mut dog = Dog::waits(at(&road, 890.0, -12.0));
        (dog.does, dog.yours) = (Does::Follows, true);
        for i in 0..3000 {
            let you = at(&road, 890.0, -12.0 - (i as f32 * 2.6 * DT).min(130.0));
            dog.live(&road, &car, Some(you), 890.0, DT);
            assert!(dog.shore.deep(&road, dog.feet.at) < DEEP, "{i}");
        }
    }
}
