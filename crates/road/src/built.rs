//! A mile worked out for quick answers: how high, how steep and what's there, for any place.

mod stand;
mod trace;

use self::trace::{COUNT, STEP, Sample, hermite, trace};
use crate::{
    Frame, Ground, HALF_WIDTH, MILE, SHOULDER, Surface, cafe,
    mile::{Along, Kind, Land, Mile, Prop, Puddle, Row, Side, Solid},
    noise::{lerp, smoothstep},
};
use glam::{Quat, Vec2, Vec3};
use std::collections::HashMap;

/// The solid things, in squares of this size.
const CELL: f32 = 24.0;
/// This much of each end belongs to the join with the next mile.
const JOIN: f32 = 110.0;

pub(crate) struct Built {
    pub mile: Mile,
    samples: Vec<Sample>,
    /// The road smoothed, by metres of -z: x and y.
    course: Vec<Vec2>,
    /// The first sample at or past each metre of -z.
    by_z: Vec<u16>,
    end: Vec3,
    props: Vec<Prop>,
    solids: HashMap<(i32, i32), Vec<Solid>>,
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
        let course = smooth(&samples, &by_z);
        let mut built = Self {
            mile,
            samples,
            course,
            by_z,
            end,
            props: vec![],
            solids: HashMap::new(),
        };
        built.props = built.stand_things();
        built.make_solid();
        built
    }

    /// Writes down what a car can't go through.
    fn make_solid(&mut self) {
        for line in self.rail_lines() {
            for ends in line.windows(2) {
                self.add_solid(Solid {
                    a: ends[0],
                    b: ends[1],
                    radius: 0.12,
                    wall: false,
                });
            }
        }
        for row in self.rows() {
            let (radius, alone) = match row.along {
                Along::Poles => (0.17, true),
                Along::Fence => (0.10, false),
                Along::Wall => (0.28, false),
            };
            for (i, &a) in row.points.iter().enumerate() {
                let next = if alone { None } else { row.points.get(i + 1) };
                self.add_solid(Solid {
                    a,
                    b: next.copied().unwrap_or(a),
                    radius,
                    wall: false,
                });
            }
        }
        for i in 0..self.props.len() {
            let Prop {
                kind,
                pos,
                yaw,
                scale,
                ..
            } = self.props[i];
            if kind == Kind::Cafe {
                self.add_walls(pos, yaw);
            }
            if let Some(radius) = kind.radius() {
                self.add_solid(Solid {
                    a: pos,
                    b: pos,
                    radius: radius * scale,
                    wall: false,
                });
            }
        }
    }

    /// In pieces: a thing is found by where its middle is.
    fn add_walls(&mut self, pos: Vec3, yaw: f32) {
        const LONG: f32 = 2.0;
        let turn = Quat::from_rotation_y(yaw);
        for [from, to] in cafe::walls() {
            let pieces = (from.distance(to) / LONG).ceil();
            let at = |i: f32| {
                let p = from.lerp(to, i / pieces);
                pos + turn * Vec3::new(p.x, 0.0, p.y)
            };
            for i in 0..pieces as i32 {
                self.add_solid(Solid {
                    a: at(i as f32),
                    b: at(i as f32 + 1.0),
                    radius: 0.12,
                    wall: true,
                });
            }
        }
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

    /// The poles, fences and walls.
    pub fn rows(&self) -> Vec<Row> {
        let row = |&(along, from, to, lateral): &(Along, f32, f32, f32)| {
            let many = ((to - from) / along.step()) as i32;
            let point = |i| {
                let s = from + i as f32 * along.step();
                self.stand(Kind::Post, s, lateral, 0.0).pos
            };
            let points = (0..=many).map(point).collect();
            Row {
                along,
                from,
                points,
            }
        };
        self.mile.rows.iter().map(row).collect()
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
                let open = smoothstep(lay_by.from, lay_by.from + 22.0, s);
                width += lay_by.width * open * (1.0 - closed(lay_by.to, s));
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
        let far = reach + 2.5;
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
}

/// How far a lay-by that ends at `to` has closed again, 0 to 1. It takes its time: a rail along it
/// swings in with it, and a car that leaves the road there should scrape along, not run into it.
fn closed(to: f32, s: f32) -> f32 {
    const LONG: f32 = 50.0;
    let from = to - 22.0;
    let t = ((s - from) / LONG).clamp(0.0, 1.0);
    lerp(t, smoothstep(0.0, 1.0, t), 0.6)
}

/// The road's course by metres of -z, smoothed over ±90 m; past the ends it goes straight on.
fn smooth(samples: &[Sample], by_z: &[u16]) -> Vec<Vec2> {
    let raw = |m: i32| {
        let m = m.clamp(0, by_z.len() as i32 - 1) as usize;
        let s = &samples[by_z[m] as usize];
        Vec2::new(s.x, s.y)
    };
    (0..by_z.len() as i32)
        .map(|m| {
            let (mut sum, mut weights) = (Vec2::ZERO, 0.0);
            for d in (-90..=90).step_by(6) {
                let w = 1.0 - (d as f32 / 96.0).powi(2);
                sum += raw(m + d) * w;
                weights += w;
            }
            sum / weights
        })
        .collect()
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
