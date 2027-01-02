//! A mile worked out for quick answers: how high, how steep and what's there, for any place.

mod drive;
mod solid;
mod stand;
mod trace;

pub(crate) use self::stand::aged;

use self::drive::Drive;
use self::trace::{COUNT, STEP, Sample, hermite, trace};
use crate::{
    Frame, Ground, HALF_WIDTH, MILE, SHOULDER, Surface,
    mile::{Kind, Land, Mile, Prop, Puddle, Side, Solid},
    noise::{lerp, noise, smoothstep},
};
use glam::{Vec2, Vec3};
use std::collections::HashMap;

/// This much of each end belongs to the join with the next mile.
const JOIN: f32 = 110.0;
const JOIN_FAR: f32 = 560.0;

pub(crate) struct Built {
    pub mile: Mile,
    samples: Vec<Sample>,
    /// The road smoothed, by metres of -z: x and y.
    course: Vec<Vec2>,
    /// The first sample at or past each metre of -z.
    by_z: Vec<u16>,
    end: Vec3,
    drives: Vec<Drive>,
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
            drives: vec![],
            props: vec![],
            solids: HashMap::new(),
        };
        built.drives = built.find_drives();
        built.props = built.stand_things();
        built.make_solid();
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
            if distance >= JOIN_FAR {
                continue;
            }
            let across = x - middle.x;
            let t = smoothstep(0.0, joins_over(across, x, z), distance);
            if t < 1.0 {
                height = lerp(middle.y + join_shape(across), height, t);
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
        // The verge drops into a ditch, and from its bottom on the land takes over.
        let tilt = -bank(p.curvature) * lateral.clamp(-bench, bench);
        let ditch = ditch(d - bench, s) * (1.0 - self.filled(x, z));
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
        } else if lateral.abs() <= bench || self.on_drive(x, z, 0.0) {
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
            way: crate::Way::Long,
            s,
            lateral,
        }
    }
}

/// How high the ground is in the ditch, `out` metres from where the gravel ends. Nobody dug it with
/// a ruler, so it's deeper in some places along the road, `s`, than in others. Any steeper and cars that
/// left the road don't get out again.
fn ditch(out: f32, s: f32) -> f32 {
    let deep = 0.56 + 0.07 * (s * 0.071).sin() + 0.04 * (s * 0.193 + 1.0).sin();
    let bank = 0.22;
    bank * smoothstep(2.8, 5.6, out) - deep * smoothstep(0.0, 2.8, out)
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

/// Over how many metres a mile's land turns into the shape all ends have. By the road it's quick; mountains
/// far from it need room, or they'd end in a wall. It wavers, so that no straight edge is seen.
fn joins_over(across: f32, x: f32, z: f32) -> f32 {
    let far = smoothstep(90.0, 700.0, across.abs());
    let wavers = 1.0 - far * 0.3 * (1.0 + noise(Vec2::new(x, z) / 170.0, 77));
    lerp(JOIN, JOIN_FAR, far) * wavers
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
