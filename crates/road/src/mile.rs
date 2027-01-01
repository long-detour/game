//! One mile as its file describes it. `built.rs` works it out for quick answers.
//!
//! A mile has its own coordinates. It starts at 0,0,0 going towards -Z, and ends going towards -Z,
//! level and straight at both ends. So any mile fits after any other.

use crate::{HALF_WIDTH, MILE, SHOULDER};
use glam::{Vec2, Vec3};

/// One piece of the route. Angles in degrees, lengths and radii in metres.
#[derive(Clone, Copy, Debug)]
pub enum Step {
    Straight(f32),
    Left { radius: f32, angle: f32 },
    Right { radius: f32, angle: f32 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

impl Side {
    pub fn sign(self) -> f32 {
        if self == Side::Left { -1.0 } else { 1.0 }
    }
}

/// What stands beside the road. The game decides how each looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Pine,
    Broadleaf,
    Bush,
    Rock,
    /// The mile's sign, with its name and who built it.
    MileSign,
    /// A yellow sign before a tight bend.
    BendLeft,
    BendRight,
    /// An arrow plate on the outside of a tight bend, pointing the way it goes.
    ChevronLeft,
    ChevronRight,
    /// A white post with a reflector.
    Post,
    Bench,
    /// White, with a lamp that turns at night.
    Lighthouse,
    /// The orange board before roadworks.
    Detour,
    /// A traffic cone. It flies when a car hits it, and the car doesn't feel it.
    Cone,
    /// A house to go into, with a counter: `cafe.rs`. It needs a lay-by with room for it.
    Cafe,
}

impl Kind {
    /// How far from its middle a car hits it. `None`: the car drives through, or over.
    pub fn radius(self) -> Option<f32> {
        match self {
            Kind::Pine | Kind::Broadleaf => Some(0.35),
            Kind::Rock => Some(0.8),
            Kind::MileSign | Kind::Bench => Some(0.6),
            Kind::Lighthouse => Some(2.5),
            Kind::Bush
            | Kind::Post
            | Kind::Detour
            | Kind::Cone
            | Kind::Cafe
            | Kind::BendLeft
            | Kind::BendRight
            | Kind::ChevronLeft
            | Kind::ChevronRight => None,
        }
    }
}

/// Something standing on the ground, in the mile's own coordinates.
#[derive(Clone, Copy, Debug)]
pub struct Prop {
    pub kind: Kind,
    pub pos: Vec3,
    /// Turn around Y in radians; 0 faces +Z, towards a driver who is setting out.
    pub yaw: f32,
    pub scale: f32,
    /// 0 to 1, for telling one from the next.
    pub variety: f32,
}

/// What a car can't go through: everything within `radius` of the line from `a` to `b`, which are
/// on the ground. A tree has both in one place; a guard rail is a row of these, end to end.
#[derive(Clone, Copy, Debug)]
pub struct Solid {
    pub a: Vec3,
    pub b: Vec3,
    pub radius: f32,
    /// Too high to climb over.
    pub wall: bool,
}

impl Solid {
    /// The nearest point of the line, seen from above.
    pub fn nearest(&self, at: Vec2) -> Vec2 {
        let (a, b) = (Vec2::new(self.a.x, self.a.z), Vec2::new(self.b.x, self.b.z));
        let along = b - a;
        let t = (at - a).dot(along) / along.length_squared().max(1e-6);
        a + along * t.clamp(0.0, 1.0)
    }

    /// From a place to its surface, seen from above.
    pub fn distance(&self, at: Vec2) -> f32 {
        self.nearest(at).distance(at) - self.radius
    }
}

/// What a mile's `land` and `trees` get to work with, for one place.
#[derive(Clone, Copy, Debug)]
pub struct Land {
    /// The mile's own coordinates.
    pub x: f32,
    pub z: f32,
    /// How far right of the road's general course this is (its bends smoothed out).
    pub across: f32,
    /// The road's general height here.
    pub level: f32,
}

/// A place to stop: level gravel beside the road.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LayBy {
    pub from: f32,
    pub to: f32,
    pub side: Side,
    pub width: f32,
}

/// What people have put along the road, piece after piece.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Along {
    /// Wooden poles with wires from one to the next.
    Poles,
    /// Posts with rails of split wood.
    Fence,
    /// Stones laid on each other without mortar.
    Wall,
    /// A table with benches, for a lay-by. It stands alone, as do those below.
    Table,
    /// A rusty barrel, for litter.
    Barrel,
    Tyre,
    /// A large red barn.
    Barn,
    /// A gate that stands open, between two posts: `Row::leaf`.
    Gate,
    Letterbox,
}

impl Along {
    /// Metres from one pole, post or piece of wall to the next.
    pub fn step(self) -> f32 {
        match self {
            Along::Poles => 36.0,
            Along::Fence => 2.6,
            Along::Wall => 0.8,
            Along::Gate => 4.0,
            _ => 1.0,
        }
    }
}

/// A row of one kind: its points are on the ground, in the mile's own coordinates.
#[derive(Clone, Debug)]
pub struct Row {
    pub along: Along,
    /// How far along the mile the first point is; the others follow by `Along::step`.
    pub from: f32,
    pub points: Vec<Vec3>,
}

impl Row {
    /// Where an open gate ends: it hangs on the first post and has swung away from the road, which
    /// is on the left of somebody who goes from the first post to the second.
    pub fn leaf(&self) -> Option<Vec3> {
        let [hung, other] = self.points[..] else {
            return None;
        };
        let way = other - hung;
        let inwards = Vec3::new(-way.z, 0.0, way.x);
        let open = inwards * 0.93 - Vec3::new(way.x, 0.0, way.z) * 0.28;
        (self.along == Along::Gate).then(|| hung + open)
    }
}

type LandFn = Box<dyn Fn(Land) -> f32 + Send + Sync>;

/// What a mile's file describes.
pub struct Mile {
    pub name: String,
    pub by: String,
    pub water: Option<f32>,
    pub(crate) route: Vec<Step>,
    /// (distance, percent uphill), eased from one to the next.
    pub(crate) grades: Vec<(f32, f32)>,
    pub(crate) land: LandFn,
    pub(crate) trees: LandFn,
    pub(crate) lay_bys: Vec<LayBy>,
    pub(crate) rails: Vec<(f32, f32, Side)>,
    pub(crate) rows: Vec<(Along, f32, f32, f32)>,
    pub(crate) drives: Vec<Vec<(f32, f32)>>,
    pub(crate) placed: Vec<(Kind, f32, f32)>,
    pub(crate) storm: Option<(f32, f32)>,
    pub(crate) puddles: Vec<Puddle>,
    pub(crate) mown: bool,
}

/// Standing water on the road, in a hollow of the asphalt: an oval, longer along the road.
#[derive(Clone, Copy, Debug)]
pub struct Puddle {
    pub s: f32,
    pub lateral: f32,
    /// Half its width; it's `Puddle::LONG` times that along the road.
    pub half: f32,
}

impl Puddle {
    pub const LONG: f32 = 2.6;

    /// How deep in it a place is: 0 outside and at the edge, 1 in the middle.
    pub fn depth(&self, s: f32, lateral: f32) -> f32 {
        let (along, across) = (s - self.s, lateral - self.lateral);
        let d = (along / (self.half * Self::LONG)).powi(2) + (across / self.half).powi(2);
        (1.0 - d).max(0.0)
    }
}

impl Mile {
    pub fn new(name: &str, by: &str) -> Self {
        Self {
            name: name.into(),
            by: by.into(),
            water: None,
            route: vec![],
            grades: vec![],
            land: Box::new(|land| land.level),
            trees: Box::new(|_| 0.0),
            lay_bys: vec![],
            rails: vec![],
            rows: vec![],
            drives: vec![],
            placed: vec![],
            storm: None,
            puddles: vec![],
            mown: false,
        }
    }

    /// Its grass is kept short, and nothing else grows in it.
    pub fn mown(mut self) -> Self {
        self.mown = true;
        self
    }

    /// Straights and bends, in order. Bends ease in and out by themselves. Lefts and rights must
    /// cancel out, and a last straight is added to make a mile.
    pub fn route(mut self, steps: &[Step]) -> Self {
        self.route = steps.to_vec();
        self
    }

    /// How steep, in percent, at some distances: `(300.0, 5.0)` climbs at 5% at 300 m.
    pub fn grades(mut self, grades: &[(f32, f32)]) -> Self {
        self.grades = grades.to_vec();
        self
    }

    /// The height of the land. Near the road it bends to meet it by itself.
    pub fn land(mut self, land: impl Fn(Land) -> f32 + Send + Sync + 'static) -> Self {
        self.land = Box::new(land);
        self
    }

    /// How thick the trees are, 0 to 1. The road stays clear by itself.
    pub fn trees(mut self, trees: impl Fn(Land) -> f32 + Send + Sync + 'static) -> Self {
        self.trees = Box::new(trees);
        self
    }

    /// Still water at this height, wherever the land is lower.
    pub fn water(mut self, height: f32) -> Self {
        self.water = Some(height);
        self
    }

    pub fn lay_by(mut self, from: f32, to: f32, side: Side, width: f32) -> Self {
        self.lay_bys.push(LayBy {
            from,
            to,
            side,
            width,
        });
        self
    }

    pub fn rail(mut self, from: f32, to: f32, side: Side) -> Self {
        self.rails.push((from, to, side));
        self
    }

    /// Poles, a fence or a wall between two distances, metres to the right of the middle.
    pub fn row(mut self, along: Along, from: f32, to: f32, lateral: f32) -> Self {
        self.rows.push((along, from, to, lateral));
        self
    }

    /// A single thing of that sort.
    pub fn stands(self, along: Along, s: f32, lateral: f32) -> Self {
        self.row(along, s, s, lateral)
    }

    /// A gravel drive with two wheel tracks, through places given as a distance along and metres to
    /// the right of the middle. It begins at the road's edge.
    pub fn drive(mut self, through: &[(f32, f32)]) -> Self {
        assert!(through.len() >= 2);
        self.drives.push(through.to_vec());
        self
    }

    /// A storm between these distances: rain, a dark sky, a wet and slippery road. It comes and
    /// goes over the first and last quarter, and has to be over at both ends of the mile.
    pub fn storm(mut self, from: f32, to: f32) -> Self {
        assert!(from >= 20.0 && to <= MILE - 20.0 && to - from >= 300.0);
        self.storm = Some((from, to));
        self
    }

    /// Standing water, where there's a storm: a distance along, metres to the right, half its width.
    pub fn puddle(mut self, s: f32, lateral: f32, half: f32) -> Self {
        self.puddles.push(Puddle { s, lateral, half });
        self
    }

    /// A detour board at `from`, and cones from there to `to`, on the gravel: the road stays clear.
    pub fn roadworks(mut self, from: f32, to: f32, side: Side) -> Self {
        const APART: f32 = 6.0;
        let outer = HALF_WIDTH + SHOULDER;
        let lateral = side.sign() * (outer + 1.0);
        self = self.place(Kind::Detour, from, lateral);
        for i in 0..((to - from - 20.0) / APART) as i32 {
            // The first few come in from the edge.
            let lateral = side.sign() * (outer - 0.25 * (i as f32).min(3.0));
            self = self.place(Kind::Cone, from + 20.0 + i as f32 * APART, lateral);
        }
        self
    }

    /// One thing, at a distance along and metres to the right of the middle (left is negative).
    pub fn place(mut self, kind: Kind, s: f32, lateral: f32) -> Self {
        self.placed.push((kind, s, lateral));
        self
    }
}
