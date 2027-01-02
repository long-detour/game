//! Crashes to order, for measuring and looking at them: the same one every time.

use crate::ground;
use car::{Car, Input, Make, WHEEL_RADIUS};
use glam::{Vec2, Vec3};
use road::{HALF_WIDTH, MILE, Road, Solid};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// Straight into a tree, at 50 km/h.
    Tree,
    /// Into a tree with one corner, at 95 km/h: that costs a wheel.
    Corner,
    /// Along a guard rail, at 80 km/h.
    Rail,
    /// Into the back of a car that stands in the lane, at 60 km/h.
    Car,
    /// Down a row of traffic cones on the gravel, at 60 km/h. It costs the car nothing.
    Cones,
    /// Through a bush, at 50 km/h, and then the brakes.
    Bush,
    /// Down the bank and into a lake, at 50 km/h.
    Lake,
}

impl Kind {
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "tree" => Some(Self::Tree),
            "corner" => Some(Self::Corner),
            "rail" => Some(Self::Rail),
            "car" => Some(Self::Car),
            "cones" => Some(Self::Cones),
            "bush" => Some(Self::Bush),
            "lake" => Some(Self::Lake),
            _ => None,
        }
    }

    /// M/s, and how many metres before it one starts: three to four seconds.
    fn run_up(self) -> (f32, f32) {
        match self {
            Self::Tree | Self::Bush | Self::Lake => (50.0 / 3.6, 45.0),
            Self::Rail => (80.0 / 3.6, 70.0),
            Self::Corner => (95.0 / 3.6, 70.0),
            Self::Car | Self::Cones => (60.0 / 3.6, 55.0),
        }
    }
}

/// Metres from the middle of the road to a row of cones.
const ROW: f32 = HALF_WIDTH + 0.5;

/// A drive that ends in a crash.
#[derive(Clone, Copy, Debug)]
pub struct Crash {
    pub kind: Kind,
    /// Where along the road it starts, and where whatever it hits is.
    pub from: f32,
    pub to: f32,
    start: Vec3,
    target: Vec3,
    speed: f32,
    /// It has hit something: hands off, feet off.
    over: bool,
}

impl Crash {
    /// The first place after `s` where it can happen; `None` if there's none on the whole lap.
    pub fn find(kind: Kind, road: &Road, s: f32) -> Option<Self> {
        let lap = road.len() as f32 * MILE;
        (0..(lap / 2.0) as i32).find_map(|i| Self::at(kind, road, s + i as f32 * 2.0))
    }

    fn at(kind: Kind, road: &Road, from: f32) -> Option<Self> {
        if kind == Kind::Lake {
            return Self::shore(road, from);
        }
        let (speed, far) = kind.run_up();
        let to = from + far;
        let lane = HALF_WIDTH * 0.5;
        // A rail comes closer slowly.
        let room = if kind == Kind::Rail { 18.0 } else { 3.5 };
        [1.0, -1.0].into_iter().find_map(|side| {
            // From the lane farther away it meets the rail less flatly.
            let start = match kind {
                Kind::Rail => -lane * side,
                Kind::Cones => ROW * side,
                Kind::Tree | Kind::Corner | Kind::Car | Kind::Bush | Kind::Lake => lane,
            };
            let start = road.beside(from, start);
            let target = match kind {
                Kind::Car => road.beside(to, lane),
                Kind::Cones => stands(road::Kind::Cone, road, to, ROW * side, 0.5)?,
                Kind::Bush => stands(road::Kind::Bush, road, to, (HALF_WIDTH + 5.0) * side, 1.5)?,
                Kind::Tree | Kind::Rail | Kind::Lake => middle(&beside(kind, road, to, side)?),
                Kind::Corner => {
                    // Past its middle on the road's side, by so much that one wheel meets it.
                    let tree = middle(&beside(kind, road, to, side)?);
                    tree - (tree - start).cross(Vec3::Y).normalize() * side * 0.78
                }
            };
            let way = target - start;
            let fits = match kind {
                // A graze: the rail runs on before and after, and always at about this angle.
                Kind::Rail => [-10.0, -5.0, 0.0, 10.0].iter().all(|d| {
                    beside(kind, road, to + d, side)
                        .is_some_and(|rail| (3.0..16.0).contains(&between(way, rail.b - rail.a)))
                }),
                _ => between(way, road.at(from).fwd) < 14.0,
            };
            // Behind a bush there has to be room to stop.
            let (end, room) = if kind == Kind::Bush {
                (target + way.normalize() * 20.0, 0.0)
            } else {
                (target, room)
            };
            (fits && clear(road, start, end, room)).then_some(Self {
                kind,
                from,
                to,
                start,
                target,
                speed,
                over: false,
            })
        })
    }

    /// Straight down to the water from beside the road, where nothing stands in the way.
    fn shore(road: &Road, s: f32) -> Option<Self> {
        let level = ground_water(road, s)?;
        let (speed, far) = Kind::Lake.run_up();
        [-1.0, 1.0].into_iter().find_map(|side| {
            let dry = |out: &i32| {
                let p = road.beside(s, *out as f32 * side);
                p.y > level
            };
            let shore = (8..240).find(|out| !dry(out))? as f32;
            let start = road.beside(s, (shore - far).max(HALF_WIDTH + 2.0) * side);
            let target = road.beside(s, shore * side);
            let mut near = vec![];
            let open = (0..60).all(|i| {
                let p = start.lerp(target, i as f32 / 40.0);
                road.solids_near(p.x, p.z, 1.6, &mut near);
                near.is_empty()
            });
            // Deep enough to go down in.
            let deep = road.beside(s, (shore + 25.0) * side).y < level - 3.0;
            (open && deep).then_some(Self {
                kind: Kind::Lake,
                from: s,
                to: s,
                start,
                target,
                speed,
                over: false,
            })
        })
    }

    /// The car as it sets out, already at speed.
    pub fn car(&self, road: &Road, make: &'static Make) -> Car {
        let up = ground(road, self.start.x, self.start.z).normal;
        let way = self.target - self.start;
        let mut car = Car::of(make, self.start, (way - up * way.dot(up)).normalize(), up);
        car.vel = car.forward() * self.speed;
        car.gear = 3;
        for wheel in &mut car.wheels {
            wheel.spin = self.speed / WHEEL_RADIUS;
        }
        car
    }

    /// What the driver does.
    pub fn drive(&mut self, car: &Car) -> Input {
        self.over |= car.thump > 1.0 && self.kind != Kind::Lake || car.water.under > 0.05;
        let way = (self.target - self.start).normalize();
        let done = (car.pos - self.start).dot(way);
        // Neither cones nor a bush stop it.
        let after = match self.kind {
            Kind::Cones => 50.0,
            Kind::Bush => 1.0,
            Kind::Tree | Kind::Corner | Kind::Rail | Kind::Car | Kind::Lake => f32::MAX,
        };
        self.over |= done > self.start.distance(self.target) + after;
        if self.over {
            let stops = self.kind == Kind::Bush;
            return Input {
                // Held on after it has stopped, the brake would reverse.
                brake: if stops && car.speed() > 1.0 { 1.0 } else { 0.0 },
                handbrake: stops,
                ..Input::default()
            };
        }
        if matches!(
            self.kind,
            Kind::Cones | Kind::Bush | Kind::Lake | Kind::Tree
        ) {
            // The ground slopes away: keeps to the line. So any car meets the tree with its middle.
            return car::follow(car, self.start + way * (done + 10.0), self.speed);
        }
        // Aims past it, so that the wheel stays still when it's near.
        car::follow(car, self.target + way * 30.0, self.speed)
    }
}

/// How high the water stands in the mile at `s`.
fn ground_water(road: &Road, s: f32) -> Option<f32> {
    road.placed(road.index_at(s)).water()
}

/// A tree or a piece of rail on that side of the road.
fn beside(kind: Kind, road: &Road, s: f32, side: f32) -> Option<Solid> {
    let mut near = vec![];
    let place = road.beside(s, (HALF_WIDTH + 3.0) * side);
    road.solids_near(place.x, place.z, 4.0, &mut near);
    let here = Vec2::new(place.x, place.z);
    // A pole or a barrel is round as well.
    near.retain(|solid| match kind {
        Kind::Tree | Kind::Corner => solid.a == solid.b && is_tree(road, solid.a),
        _ => !solid.wall && solid.a != solid.b,
    });
    near.into_iter()
        .min_by(|a, b| a.distance(here).total_cmp(&b.distance(here)))
}

fn is_tree(road: &Road, at: Vec3) -> bool {
    let mile = road.placed(road.index_of(at.z));
    let here = Vec2::new(at.x - mile.origin.x, at.z - mile.origin.z);
    let mut trees = mile
        .props()
        .iter()
        .filter(|prop| matches!(prop.kind, road::Kind::Pine | road::Kind::Broadleaf));
    trees.any(|prop| Vec2::new(prop.pos.x, prop.pos.z).distance(here) < 0.3)
}

/// The first thing of this kind that stands so far to the right of the middle there, or nearly.
fn stands(kind: road::Kind, road: &Road, s: f32, lateral: f32, nearly: f32) -> Option<Vec3> {
    let place = road.beside(s, lateral);
    let mile = road.placed(road.index_at(s));
    let mut all = mile.props().iter().filter(|p| p.kind == kind);
    all.find(|it| (mile.origin + it.pos).distance(place) < nearly)
        .map(|it| mile.origin + it.pos)
}

fn middle(solid: &Solid) -> Vec3 {
    (solid.a + solid.b) * 0.5
}

/// Degrees between two ways along the ground.
fn between(a: Vec3, b: Vec3) -> f32 {
    Vec2::new(a.x, a.z)
        .angle_to(Vec2::new(b.x, b.z))
        .to_degrees()
        .abs()
}

/// Nothing in the way, no ditch and no bank, until `room` metres before it.
fn clear(road: &Road, start: Vec3, target: Vec3, room: f32) -> bool {
    let far = start.distance(target);
    let mut near: Vec<Solid> = vec![];
    (0..(far - room) as usize).all(|i| {
        let p = start.lerp(target, i as f32 / far);
        road.solids_near(p.x, p.z, 1.3, &mut near);
        near.is_empty() && (road.height(p.x, p.z) - p.y).abs() < 0.7
    })
}
