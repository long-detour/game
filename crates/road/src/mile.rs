//! One mile: what its file says (`Mile`), and that worked out for quick answers (`Built`).
//!
//! A mile has its own coordinates. It starts at 0,0,0 going towards -Z, and ends going towards -Z,
//! level and straight at both ends. So any mile fits after any other.

use crate::{
    Frame, Ground, HALF_WIDTH, MILE, SHOULDER, Surface,
    noise::{hash, lerp, smoothstep},
};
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
}

impl Kind {
    /// How far from its middle a car hits it. `None`: the car drives through, or over.
    pub fn radius(self) -> Option<f32> {
        match self {
            Kind::Pine | Kind::Broadleaf => Some(0.35),
            Kind::Rock => Some(0.8),
            Kind::MileSign | Kind::Bench => Some(0.6),
            Kind::Bush
            | Kind::Post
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
struct LayBy {
    from: f32,
    to: f32,
    side: Side,
    width: f32,
}

type LandFn = Box<dyn Fn(Land) -> f32 + Send + Sync>;

/// What a mile's file describes.
pub struct Mile {
    pub name: String,
    pub by: String,
    pub water: Option<f32>,
    route: Vec<Step>,
    /// (distance, percent uphill), eased from one to the next.
    grades: Vec<(f32, f32)>,
    land: LandFn,
    trees: LandFn,
    lay_bys: Vec<LayBy>,
    rails: Vec<(f32, f32, Side)>,
    placed: Vec<(Kind, f32, f32)>,
    storm: Option<(f32, f32)>,
    puddles: Vec<Puddle>,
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
            placed: vec![],
            storm: None,
            puddles: vec![],
        }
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

    /// One thing, at a distance along and metres to the right of the middle (left is negative).
    pub fn place(mut self, kind: Kind, s: f32, lateral: f32) -> Self {
        self.placed.push((kind, s, lateral));
        self
    }
}

const STEP: f32 = 1.0;
const COUNT: usize = 1611;
/// The solid things, in squares of this size.
const CELL: f32 = 24.0;
/// This much of each end belongs to the join with the next mile.
const JOIN: f32 = 110.0;

#[derive(Clone, Copy, Default)]
struct Sample {
    x: f32,
    y: f32,
    z: f32,
    heading: f32,
    curvature: f32,
    grade: f32,
}

pub(crate) struct Built {
    pub mile: Mile,
    samples: Vec<Sample>,
    /// The road smoothed, by metres of -z: x and y.
    course: Vec<Vec2>,
    /// The first sample at or past each metre of -z.
    by_z: Vec<u16>,
    end: Vec3,
    props: Vec<Prop>,
    solids: std::collections::HashMap<(i32, i32), Vec<Solid>>,
}

impl Built {
    pub fn new(mile: Mile) -> Self {
        let samples = trace(&mile);
        let at = |s: f32| hermite(&samples, s);
        let last = at(MILE);
        let end = Vec3::new(last.x, last.y, last.z);

        let metres = (-end.z).ceil() as usize + 1;
        let mut by_z = Vec::with_capacity(metres);
        let mut i = 0;
        for m in 0..metres {
            while i + 1 < samples.len() && -samples[i].z < m as f32 {
                i += 1;
            }
            by_z.push(i as u16);
        }
        // Smoothed over ±90 m; past the ends the road goes straight on.
        let raw = |m: i32| {
            let m = m.clamp(0, metres as i32 - 1) as usize;
            let s = &samples[by_z[m] as usize];
            Vec2::new(s.x, s.y)
        };
        let course = (0..metres as i32)
            .map(|m| {
                let (mut sum, mut weights) = (Vec2::ZERO, 0.0);
                for d in (-90..=90).step_by(6) {
                    let w = 1.0 - (d as f32 / 96.0).powi(2);
                    sum += raw(m + d) * w;
                    weights += w;
                }
                sum / weights
            })
            .collect();

        let mut built = Self {
            mile,
            samples,
            course,
            by_z,
            end,
            props: vec![],
            solids: default(),
        };
        built.props = built.stand_things();
        for line in built.rail_lines() {
            for ends in line.windows(2) {
                built.add_solid(Solid {
                    a: ends[0],
                    b: ends[1],
                    radius: 0.12,
                });
            }
        }
        for i in 0..built.props.len() {
            let Prop {
                kind, pos, scale, ..
            } = built.props[i];
            if let Some(radius) = kind.radius() {
                built.add_solid(Solid {
                    a: pos,
                    b: pos,
                    radius: radius * scale,
                });
            }
        }
        built
    }

    pub fn end(&self) -> Vec3 {
        self.end
    }

    pub fn storm(&self, s: f32) -> f32 {
        let Some((from, to)) = self.mile.storm else {
            return 0.0;
        };
        let ease = (to - from) * 0.25;
        smoothstep(from, from + ease, s) * (1.0 - smoothstep(to - ease, to, s))
    }

    pub fn puddles(&self) -> &[Puddle] {
        &self.mile.puddles
    }

    /// The front of each guard rail, as a line on the ground, a point a metre.
    pub fn rail_lines(&self) -> Vec<Vec<Vec3>> {
        let line = |&(from, to, side): &(f32, f32, Side)| {
            (0..=(to - from) as i32)
                .map(|i| {
                    let s = from + i as f32;
                    self.stand(Kind::Post, s, self.rail_at(s, side), 0.0).pos
                })
                .collect()
        };
        self.mile.rails.iter().map(line).collect()
    }

    fn rail_at(&self, s: f32, side: Side) -> f32 {
        side.sign() * (self.bench(s, side.sign()) + 0.45)
    }

    pub fn props(&self) -> &[Prop] {
        &self.props
    }

    pub fn at(&self, s: f32) -> Frame {
        let p = hermite(&self.samples, s);
        let bank = bank(p.curvature);
        let flat = Vec3::new(p.heading.sin(), 0.0, -p.heading.cos());
        let fwd = (flat + Vec3::Y * p.grade).normalize();
        let right = (Vec3::new(-flat.z, 0.0, flat.x) - Vec3::Y * bank).normalize();
        Frame {
            pos: Vec3::new(p.x, p.y, p.z),
            fwd,
            right,
            up: right.cross(fwd).normalize(),
            curvature: p.curvature,
            grade: p.grade,
            bank,
            half_width: HALF_WIDTH,
        }
    }

    pub fn nearest(&self, x: f32, z: f32) -> (f32, f32) {
        let m = (-z).clamp(0.0, (self.by_z.len() - 1) as f32) as usize;
        let guess = self.by_z[m] as usize;
        let across = (x - self.samples[guess].x).abs();
        // The nearest point can't be further along than this place is far from the road.
        let reach = (across.min(260.0) * 1.05) as usize + 2;
        let (from, to) = (guess.saturating_sub(reach), (guess + reach).min(COUNT - 1));
        let stride = (reach / 12).clamp(1, 8);
        let mut best = (f32::MAX, guess);
        for i in (from..=to).step_by(stride) {
            let p = &self.samples[i];
            let d = (p.x - x).powi(2) + (p.z - z).powi(2);
            if d < best.0 {
                best = (d, i);
            }
        }
        let mut s = best.1 as f32 * STEP;
        let mut lateral = 0.0;
        for _ in 0..4 {
            let p = hermite(&self.samples, s);
            let (sin, cos) = p.heading.sin_cos();
            let (dx, dz) = (x - p.x, z - p.z);
            lateral = dx * cos + dz * sin;
            let along = dx * sin - dz * cos;
            // On the inside of a bend, a step along the middle covers less ground.
            let next = s + along / (1.0 - lateral * p.curvature).max(0.3);
            if (next - s).abs() < 1e-4 {
                break;
            }
            s = next.clamp(0.0, MILE);
        }
        (s, lateral)
    }

    /// How far from the middle the level ground goes on this side, and where asphalt ends.
    fn bench(&self, s: f32, side: f32) -> f32 {
        let mut width = HALF_WIDTH + SHOULDER;
        for lay_by in &self.mile.lay_bys {
            if lay_by.side.sign() == side {
                let open = smoothstep(lay_by.from, lay_by.from + 22.0, s)
                    * (1.0 - smoothstep(lay_by.to - 22.0, lay_by.to, s));
                width += lay_by.width * open;
            }
        }
        width
    }

    fn describe(&self, x: f32, z: f32) -> Land {
        let m = (-z).clamp(0.0, (self.course.len() - 1) as f32);
        let i = (m as usize).min(self.course.len() - 2);
        let course = self.course[i].lerp(self.course[i + 1], m - i as f32);
        Land {
            x,
            z,
            across: x - course.x,
            level: course.y,
        }
    }

    /// The land before the road was built through it.
    fn wild(&self, x: f32, z: f32) -> f32 {
        let own = (self.mile.land)(self.describe(x, z));
        // Every mile's ends have the same shape, so any two fit.
        let from_start = -z;
        let from_end = z - self.end.z;
        let mut height = own;
        for (distance, middle) in [(from_start, Vec2::ZERO), (from_end, self.end.truncate())] {
            let t = smoothstep(0.0, JOIN, distance);
            if t < 1.0 {
                height = lerp(middle.y + join_shape(x - middle.x), height, t);
            }
        }
        height
    }

    fn section(&self, x: f32, z: f32) -> (f32, f32, f32) {
        let (s, lateral) = self.nearest(x, z);
        let d = lateral.abs();
        let bench = self.bench(s, lateral.signum());
        if d > bench + 60.0 {
            return (self.wild(x, z), s, lateral);
        }
        let p = hermite(&self.samples, s);
        // The verge drops a little into a ditch, and from there the land takes over.
        let tilt = -bank(p.curvature) * lateral.clamp(-bench, bench);
        let ditch = -0.38 * smoothstep(bench, bench + 2.6, d);
        let made = p.y + tilt + ditch;
        if d <= bench + 2.6 {
            return (made, s, lateral);
        }
        let wild = self.wild(x, z);
        // Deep cuts and high banks take more room.
        // But on the inside of a bend, not to its centre, where every bit of road is as near.
        let inside = (p.curvature * lateral.signum()).max(1e-4);
        let most = (0.85 / inside - bench - 2.6).clamp(8.0, 57.0);
        let room = (12.0 + (wild - made).abs() * 2.6).min(most);
        let t = smoothstep(bench + 2.6, bench + 2.6 + room, d);
        (lerp(made, wild, t), s, lateral)
    }

    pub fn height(&self, x: f32, z: f32) -> f32 {
        self.section(x, z).0
    }

    pub fn ground(&self, x: f32, z: f32) -> Ground {
        let (height, s, lateral) = self.section(x, z);
        let bench = self.bench(s, lateral.signum());
        let surface = if lateral.abs() <= HALF_WIDTH {
            Surface::Asphalt
        } else if lateral.abs() <= bench {
            Surface::Gravel
        } else {
            Surface::Grass
        };
        let normal = if lateral.abs() < bench - 0.3 {
            self.at(s).up
        } else {
            const E: f32 = 0.3;
            let dx = self.height(x + E, z) - height;
            let dz = self.height(x, z + E) - height;
            Vec3::new(-dx, E, -dz).normalize()
        };
        Ground {
            height,
            normal,
            surface,
            s,
            lateral,
        }
    }

    fn add_solid(&mut self, solid: Solid) {
        let middle = (solid.a + solid.b) / 2.0;
        let cell = |v: f32| (v / CELL).floor() as i32;
        let key = (cell(middle.x), cell(middle.z));
        self.solids.entry(key).or_default().push(solid);
    }

    pub fn solids_near(&self, at: Vec2, reach: f32, mut each: impl FnMut(Solid)) {
        // The thickest thing, with room to spare.
        let far = reach + 2.0;
        let cell = |v: f32| (v / CELL).floor() as i32;
        for cx in cell(at.x - far)..=cell(at.x + far) {
            for cz in cell(at.y - far)..=cell(at.y + far) {
                for &solid in self.solids.get(&(cx, cz)).into_iter().flatten() {
                    if solid.distance(at) < reach {
                        each(solid);
                    }
                }
            }
        }
    }

    fn stand(&self, kind: Kind, s: f32, lateral: f32, turn: f32) -> Prop {
        let frame = self.at(s);
        let flat = Vec3::new(frame.right.x, 0.0, frame.right.z).normalize();
        let p = frame.pos + flat * lateral;
        let heading = frame.fwd.x.atan2(-frame.fwd.z);
        Prop {
            kind,
            pos: Vec3::new(p.x, self.height(p.x, p.z), p.z),
            yaw: turn - heading,
            scale: 1.0,
            variety: hash(s as i32, lateral as i32, 5),
        }
    }

    fn stand_things(&self) -> Vec<Prop> {
        let mut props = vec![];
        props.push(self.stand(Kind::MileSign, 24.0, HALF_WIDTH + 3.0, 0.0));
        for &(kind, s, lateral) in &self.mile.placed {
            let mut prop = self.stand(kind, s, lateral, 0.0);
            // A tree somebody chose a place for is a fine one.
            if matches!(kind, Kind::Pine | Kind::Broadleaf) {
                prop.scale = 1.3;
            }
            props.push(prop);
        }
        let railed = |s: f32, side: Side| {
            let rails = &self.mile.rails;
            rails
                .iter()
                .any(|r| r.2 == side && s > r.0 - 3.0 && s < r.1 + 3.0)
        };
        for i in 1..(MILE / 40.0) as i32 {
            let s = i as f32 * 40.0;
            for side in [Side::Left, Side::Right] {
                if !railed(s, side) {
                    let lateral = side.sign() * (self.bench(s, side.sign()) + 0.5);
                    props.push(self.stand(Kind::Post, s, lateral, 0.0));
                }
            }
        }
        // Tight bends get arrows on the outside, turned towards who's coming.
        let mut s = 30.0;
        while s < MILE - 30.0 {
            let k = self.at(s).curvature;
            if k.abs() < 1.0 / 95.0 {
                s += 1.0;
                continue;
            }
            let (kind, side) = if k > 0.0 {
                (Kind::ChevronRight, Side::Left)
            } else {
                (Kind::ChevronLeft, Side::Right)
            };
            let lateral = side.sign() * (self.bench(s, side.sign()) + 1.5);
            props.push(self.stand(kind, s, lateral, side.sign() * 0.25));
            s += 15.0;
        }
        self.plant(&mut props);
        props
    }

    /// Trees, bushes and rocks on a jittered grid, as thick as the mile's `trees` says.
    fn plant(&self, props: &mut Vec<Prop>) {
        const GRID: f32 = 6.5;
        let kept: Vec<Vec2> = props.iter().map(|p| Vec2::new(p.pos.x, p.pos.z)).collect();
        for row in 0..(-self.end.z / GRID) as i32 {
            for column in -62..=62 {
                let (h1, h2) = (hash(column, row, 1), hash(column, row, 2));
                let z = -(row as f32 + h1) * GRID;
                let middle = self.describe(0.0, z);
                let x = -middle.across + (column as f32 + h2) * GRID;
                let land = self.describe(x, z);
                let density = (self.mile.trees)(land);
                let dice = hash(column, row, 3);
                if dice > density && dice > 0.06 {
                    continue;
                }
                let (height, s, lateral) = self.section(x, z);
                let clear = lateral.abs() - self.bench(s, lateral.signum());
                let wet = self.mile.water.is_some_and(|w| height < w + 0.5);
                // On the outside of a bend, more room for whoever comes off it.
                let bend = -self.at(s).curvature * lateral.signum();
                let verge = 3.2 + 6.0 * smoothstep(1.0 / 600.0, 1.0 / 200.0, bend);
                if clear < verge || wet {
                    continue;
                }
                let place = Vec2::new(x, z);
                if clear < 12.0 && kept.iter().any(|k| k.distance(place) < 3.5) {
                    continue;
                }
                let pick = hash(column, row, 4);
                let size = hash(column, row, 5);
                let kind = if dice > density {
                    // Open ground: something low, now and then.
                    if pick < 0.75 { Kind::Bush } else { Kind::Rock }
                } else if clear < verge + 2.2 {
                    Kind::Bush
                } else if pick < 0.72 {
                    Kind::Pine
                } else if pick < 0.90 {
                    Kind::Broadleaf
                } else {
                    Kind::Bush
                };
                props.push(Prop {
                    kind,
                    pos: Vec3::new(x, height, z),
                    yaw: pick * 61.0,
                    scale: 0.7 + 0.65 * size,
                    variety: hash(column, row, 6),
                });
            }
        }
    }
}

fn default<T: Default>() -> T {
    T::default()
}

/// The land's height above the road where one mile meets the next, by metres to the right.
fn join_shape(across: f32) -> f32 {
    26.0 * smoothstep(20.0, 260.0, across) + 60.0 * smoothstep(200.0, 900.0, across)
        - 3.0 * smoothstep(10.0, 90.0, -across)
        + 45.0 * smoothstep(250.0, 1000.0, -across)
}

/// Drop per metre to the right: bends lean inwards, as on a real road, up to 6.5%.
fn bank(curvature: f32) -> f32 {
    (curvature * 8.5).clamp(-0.065, 0.065)
}

/// Walks the route, and writes down where it is each metre.
fn trace(mile: &Mile) -> Vec<Sample> {
    // Pieces of road whose curvature goes evenly from one value to another: (length, from, to).
    let mut pieces: Vec<(f32, f32, f32)> = vec![];
    for step in &mile.route {
        let (radius, angle) = match *step {
            Step::Straight(length) => {
                pieces.push((length, 0.0, 0.0));
                continue;
            }
            Step::Right { radius, angle } => (radius, angle),
            Step::Left { radius, angle } => (-radius, angle),
        };
        let arc = radius.abs() * angle.to_radians();
        let ease = (arc * 0.6).min(18.0 + radius.abs() * 0.18);
        let k = 1.0 / radius;
        pieces.extend([(ease, 0.0, k), (arc - ease, k, k), (ease, k, 0.0)]);
    }
    let length: f32 = pieces.iter().map(|p| p.0).sum();
    assert!(
        length < MILE - 20.0,
        "{}: the route is {length:.0} m, too long for a mile",
        mile.name
    );
    pieces.push((MILE - length + 10.0, 0.0, 0.0));

    let curvature = |s: f32| {
        let mut from = 0.0;
        for &(length, a, b) in &pieces {
            if s <= from + length {
                return lerp(a, b, (s - from) / length.max(1e-6));
            }
            from += length;
        }
        0.0
    };
    let grade = |s: f32| {
        let mut before = (0.0, 0.0);
        for &(at, percent) in mile.grades.iter().chain(&[(MILE - 40.0, 0.0)]) {
            if s < at {
                let t = smoothstep(before.0, at, s);
                return lerp(before.1, percent, t) / 100.0;
            }
            before = (at, percent);
        }
        0.0
    };

    const FINE: usize = 20;
    let h = (STEP / FINE as f32) as f64;
    let (mut x, mut y, mut z, mut heading) = (0f64, 0f64, 0f64, 0f64);
    let mut samples = Vec::with_capacity(COUNT);
    for i in 0..COUNT {
        let s = i as f32 * STEP;
        samples.push(Sample {
            x: x as f32,
            y: y as f32,
            z: z as f32,
            heading: heading as f32,
            curvature: curvature(s),
            grade: grade(s),
        });
        for j in 0..FINE {
            let mid = s + (j as f32 + 0.5) * h as f32;
            let k = curvature(mid) as f64;
            let half = heading + k * h / 2.0;
            x += half.sin() * h;
            z -= half.cos() * h;
            y += grade(mid) as f64 * h;
            heading += k * h;
        }
    }
    samples
}

/// The road between two samples, with no corners in it.
fn hermite(samples: &[Sample], s: f32) -> Sample {
    let u = (s / STEP).clamp(0.0, (COUNT - 1) as f32);
    let i = (u as usize).min(COUNT - 2);
    let t = u - i as f32;
    let (a, b) = (&samples[i], &samples[i + 1]);
    let (t2, t3) = (t * t, t * t * t);
    let curve = |p0: f32, d0: f32, p1: f32, d1: f32| {
        (2.0 * t3 - 3.0 * t2 + 1.0) * p0
            + (t3 - 2.0 * t2 + t) * d0 * STEP
            + (3.0 * t2 - 2.0 * t3) * p1
            + (t3 - t2) * d1 * STEP
    };
    Sample {
        x: curve(a.x, a.heading.sin(), b.x, b.heading.sin()),
        z: curve(a.z, -a.heading.cos(), b.z, -b.heading.cos()),
        y: curve(a.y, a.grade, b.y, b.grade),
        heading: lerp(a.heading, b.heading, t),
        curvature: lerp(a.curvature, b.curvature, t),
        grade: lerp(a.grade, b.grade, t),
    }
}
