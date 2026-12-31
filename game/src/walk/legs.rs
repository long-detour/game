//! How you walk: over the ground, not through trees, rails and cars, and into water only so far.
//! Nothing here draws.

use super::jetty::Jetty;
use crate::world::TheRoad;
use bevy::math::{Quat, Vec2, Vec3};
use car::Ground;

/// From the soles to the eyes, metres.
pub const EYES: f32 = 1.68;
/// Metres a second.
const WALK: f32 = 2.6;
const RUN: f32 = 6.2;
/// How fast a jump begins: about half a metre high.
const JUMP: f32 = 3.2;
/// Half as wide as you are, metres.
const WIDE: f32 = 0.32;
/// The steepest you climb: metres up for each metre along.
const STEEP: f32 = 1.0;
/// Deeper than this you don't go in.
const DEEP: f32 = 1.1;
/// From where on you climb over a guard rail, metres.
const RAIL: f32 = 0.7;
/// Half a car, across and along.
const CAR: Vec2 = Vec2::new(0.95, 2.25);
const CAR_HIGH: f32 = 1.4;

/// A car that's in the way: where it is, how it's turned and where it goes.
#[derive(Clone, Copy)]
pub struct Body {
    pub at: Vec3,
    pub turned: Quat,
    pub going: Vec3,
}

impl Body {
    /// The shortest way out for somebody at `p`: which way, and how far. Less than 0 is beside it.
    pub fn out(&self, p: Vec3) -> (Vec3, f32) {
        let to = self.turned.inverse() * (p - self.at);
        let far = Vec2::new(to.x.abs(), to.z.abs()) - CAR;
        let side = Vec3::new(to.x.signum(), 0.0, 0.0);
        let end = Vec3::new(0.0, 0.0, to.z.signum());
        let (way, far) = if far.x > 0.0 && far.y > 0.0 {
            // Round the corner.
            (side * far.x + end * far.y, far.length())
        } else if far.x > far.y {
            (side, far.x)
        } else {
            (end, far.y)
        };
        let way = (self.turned * way).with_y(0.0).normalize_or(Vec3::X);
        (way, -far)
    }
}

/// What you want to do.
#[derive(Clone, Copy, Default)]
pub struct Wish {
    /// To the right and ahead, as you look; at most 1 long.
    pub to: Vec2,
    pub run: bool,
    pub jump: bool,
}

/// What's around you.
pub struct Place<'a> {
    pub ground: &'a TheRoad,
    /// How high the water stands, if there's any.
    pub water: Option<f32>,
    pub cars: &'a [Body],
    pub jetty: Option<Jetty>,
}

impl Place<'_> {
    /// What your soles are on at `p`.
    fn height(&self, p: Vec3) -> f32 {
        let ground = self.ground.at(p.x, p.z).height;
        let planks = self.jetty.and_then(|jetty| jetty.top(p, 0.0));
        planks.map_or(ground, |planks| planks.max(ground))
    }
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Legs {
    /// Where your soles are.
    pub at: Vec3,
    pub going: Vec3,
    /// Which way you look: to the left of -Z, and up, in radians.
    pub yaw: f32,
    pub pitch: f32,
    pub stands: bool,
    /// Counted in steps.
    pub stride: f32,
    /// Climbing over a guard rail: 0 beside it, 1 on top.
    pub over: f32,
}

impl Legs {
    /// Moves for `dt` seconds. A foot that comes down says how hard, 0 to 1.
    pub fn step(&mut self, dt: f32, wish: Wish, place: &Place) -> Option<f32> {
        let turn = Quat::from_rotation_y(self.yaw);
        let to = wish.to.clamp_length_max(1.0);
        let fast = if wish.run { RUN } else { WALK };
        let fast = fast * self.wade(place.water) * (1.0 - 0.75 * self.over);
        let wanted = turn * Vec3::new(to.x, 0.0, -to.y) * fast;
        // In the air there's little to push against.
        let grip = 1.0 - (-dt / if self.stands { 0.09 } else { 0.9 }).exp();
        let flat = self.going.with_y(0.0).lerp(wanted, grip);
        self.going = flat.with_y(self.going.y - 9.81 * dt);
        let mut foot = None;
        if self.stands && wish.jump {
            self.going.y = JUMP;
            self.stands = false;
            foot = Some(0.6);
        }
        self.walk(dt, place);
        self.at.y += self.going.y * dt;
        let floor = place.height(self.at);
        // Downhill the feet stay on the ground.
        let sticks = self.stands && self.at.y - floor < 0.3;
        if self.at.y <= floor || sticks {
            if !self.stands {
                foot = Some((-self.going.y / 5.0).clamp(0.3, 1.0));
                self.stride = 0.0;
            }
            (self.at.y, self.going.y, self.stands) = (floor, 0.0, true);
            let before = self.stride;
            let fast = self.going.length();
            // Longer steps the faster you go.
            self.stride += fast * dt / (0.62 + 0.09 * fast);
            if self.stride.floor() > before.floor() {
                foot = Some((0.25 + 0.1 * fast).min(1.0));
            }
        } else {
            self.stands = false;
        }
        foot
    }

    /// Water slows you down.
    fn wade(&self, water: Option<f32>) -> f32 {
        let deep = water.map_or(0.0, |water| (water - self.at.y).max(0.0));
        1.0 - 0.7 * (deep / DEEP).min(1.0)
    }

    /// Along the ground, and out of whatever is in the way.
    fn walk(&mut self, dt: f32, place: &Place) {
        let from = self.at;
        for way in [Vec3::X, Vec3::Z] {
            let next = self.at + way * self.going.dot(way) * dt;
            let height = |p: Vec3| place.height(p);
            let far = next.distance(self.at);
            let climbs = height(next) - self.at.y.max(height(self.at));
            let drowns = place.water.is_some_and(|w| height(next) < w - DEEP)
                && height(next) < height(self.at);
            if climbs > STEEP * far + 0.02 || drowns {
                self.going -= way * self.going.dot(way);
            } else {
                self.at = next;
            }
        }
        self.pass(&place.ground.0);
        for car in place.cars {
            let (out, deep) = car.out(self.at);
            if deep > -WIDE && (self.at.y - car.at.y).abs() < CAR_HIGH {
                self.push(out, deep + WIDE, car.going);
            }
        }
        // Between two things that both push, you stay where you were.
        if !self.at.is_finite() {
            self.at = from;
        }
    }

    /// Round trees and rocks, and over a guard rail.
    fn pass(&mut self, road: &road::Road) {
        let mut near = vec![];
        road.solids_near(self.at.x, self.at.z, WIDE + RAIL, &mut near);
        self.over = 0.0;
        for solid in near {
            let here = Vec2::new(self.at.x, self.at.z);
            let far = solid.distance(here);
            if solid.a != solid.b && !solid.wall {
                let t = (1.0 - far.max(0.0) / RAIL).clamp(0.0, 1.0);
                self.over = self.over.max(t * t * (3.0 - 2.0 * t));
            } else if far < WIDE {
                let out = (here - solid.nearest(here)).normalize_or(Vec2::Y);
                self.push(Vec3::new(out.x, 0.0, out.y), WIDE - far, Vec3::ZERO);
            }
        }
    }

    /// Out of something that goes at `theirs`.
    fn push(&mut self, out: Vec3, deep: f32, theirs: Vec3) {
        self.at += out * deep;
        let into = (self.going - theirs).dot(out);
        if into < 0.0 {
            self.going -= out * into;
        }
    }

    /// Where your eyes are; they rise and fall a little with each step.
    pub fn eyes(&self) -> Vec3 {
        let fast = (self.going.with_y(0.0).length() / RUN).min(1.0);
        let nod = (self.stride * std::f32::consts::TAU).cos() * 0.022 * fast;
        self.at + Vec3::Y * (EYES + nod + 0.45 * self.over)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn walk(road: &TheRoad, legs: &mut Legs, seconds: f32, wish: Wish, cars: &[Body]) -> u32 {
        let mut feet = 0;
        for _ in 0..(seconds / DT) as u32 {
            let water = road.0.placed(road.0.index_of(legs.at.z)).water();
            let place = Place {
                ground: road,
                water,
                cars,
                jetty: None,
            };
            feet += u32::from(legs.step(DT, wish, &place).is_some());
            let floor = road.0.height(legs.at.x, legs.at.z);
            assert!(legs.at.y > floor - 0.01, "under the ground at {}", legs.at);
        }
        feet
    }

    fn on(road: &TheRoad, s: f32, lateral: f32) -> Legs {
        let p = road.0.beside(s, lateral);
        let f = road.0.at(s).fwd;
        Legs {
            at: p.with_y(road.0.height(p.x, p.z)),
            yaw: (-f.x).atan2(-f.z),
            stands: true,
            ..Default::default()
        }
    }

    const AHEAD: Wish = Wish {
        to: Vec2::Y,
        run: false,
        jump: false,
    };

    #[test]
    fn walks_at_a_walk_and_ahead_is_where_you_look() {
        let road = TheRoad::default();
        let mut legs = on(&road, 1900.0, 0.0);
        let from = legs.at;
        let feet = walk(&road, &mut legs, 10.0, AHEAD, &[]);
        let went = (legs.at - from).dot(road.0.at(1900.0).fwd);
        assert!((23.0..26.5).contains(&went), "{went} m");
        assert!((20..40).contains(&feet), "{feet} steps");
    }

    #[test]
    fn climbs_over_the_rail_and_down_to_the_lake() {
        let road = TheRoad::default();
        // Beside the bench, with your back to the road.
        let mut legs = on(&road, 890.0, -7.0);
        legs.yaw += 1.57;
        let run = Wish { run: true, ..AHEAD };
        walk(&road, &mut legs, 40.0, run, &[]);
        let water = road.0.placed(0).water().unwrap();
        assert!(
            legs.at.y < water,
            "{} is {} m up",
            legs.at,
            legs.at.y - water
        );
    }

    #[test]
    fn a_jump_comes_down_again() {
        let road = TheRoad::default();
        let mut legs = on(&road, 1900.0, 0.0);
        let floor = legs.at.y;
        let place = Place {
            ground: &road,
            water: None,
            cars: &[],
            jetty: None,
        };
        let mut high = 0.0f32;
        for i in 0..90 {
            let wish = Wish {
                jump: i == 0,
                ..Default::default()
            };
            legs.step(DT, wish, &place);
            high = high.max(legs.at.y - floor);
        }
        assert!((0.4..0.6).contains(&high), "{high} m");
        assert!(legs.stands && (legs.at.y - floor).abs() < 0.05);
    }

    #[test]
    fn a_car_is_in_the_way_and_pushes() {
        let road = TheRoad::default();
        let mut legs = on(&road, 1900.0, 0.0);
        let f = road.0.at(1900.0);
        let mut car = Body {
            at: legs.at + f.fwd * 6.0,
            turned: Quat::from_rotation_y(legs.yaw),
            going: Vec3::ZERO,
        };
        walk(&road, &mut legs, 5.0, AHEAD, &[car]);
        assert!(car.out(legs.at).1 < -WIDE + 0.02);
        assert!((legs.at - car.at).dot(f.fwd) < -2.4);
        // It backs into you, at a walk.
        car.going = -f.fwd;
        for _ in 0..240 {
            car.at += car.going * DT;
            walk(&road, &mut legs, DT * 1.5, Wish::default(), &[car]);
            assert!(car.out(legs.at).1 < 0.0);
        }
    }

    #[test]
    fn nobody_drowns_or_gets_stuck_in_the_ground() {
        let road = TheRoad::default();
        for i in 0..64 {
            let s = i as f32 * 100.0;
            for side in [-1.0f32, 1.0] {
                let mut legs = on(&road, s, 3.0 * side);
                legs.yaw -= side * 1.57;
                let run = Wish { run: true, ..AHEAD };
                walk(&road, &mut legs, 15.0, run, &[]);
                let water = road.0.placed(road.0.index_of(legs.at.z)).water();
                assert!(water.is_none_or(|w| legs.at.y > w - DEEP - 0.35), "at {s}");
            }
        }
    }

    #[test]
    fn into_the_cafe_by_the_door_and_not_through_the_wall() {
        let road = TheRoad::default();
        let mile = (0..road.0.len() as i64).map(|i| road.0.placed(i));
        let house = mile
            .flat_map(|mile| mile.props().iter().map(move |prop| (mile.origin, prop)))
            .find(|(_, prop)| prop.kind == road::Kind::Cafe);
        let (origin, prop) = house.expect("a café");
        let turn = Quat::from_rotation_y(prop.yaw);
        let ends_at = |x: f32| {
            let p = origin + prop.pos + turn * Vec3::new(x, 0.0, 3.0);
            let mut legs = Legs {
                at: p.with_y(road.0.height(p.x, p.z)),
                yaw: prop.yaw,
                stands: true,
                ..Default::default()
            };
            walk(&road, &mut legs, 3.0, Wish { run: true, ..AHEAD }, &[]);
            (turn.inverse() * (legs.at - origin - prop.pos)).z
        };
        let door = road::cafe::DOOR;
        assert!(ends_at((door.0 + door.1) / 2.0) < -5.0, "not in");
        assert!(ends_at(-1.0) > 0.3, "through the window");
    }
}
