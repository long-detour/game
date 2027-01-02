//! A race track: a road that closes on itself, where `s` counts from the start line and wraps round.
//! Its line, its width and the land come from `crates/road/lap/`, which says whose they are.

mod banks;
mod land;
pub(crate) mod near;
mod walls;

use self::{land::Land, near::Near};
use crate::{
    Frame, Ground, Side, Solid, Surface,
    noise::{lerp, smoothstep},
};
use glam::{Vec2, Vec3};

pub use self::banks::{BANKS, Bank, CREST};

/// The narrowest places in the file are mistakes of whoever measured them from above.
const NARROWEST: f32 = 5.0;
/// Level ground beside the asphalt, and the metres it then takes to become the land. Together less
/// than half the way to the nearest other part of the lap, so that two parts never meet in a step.
const LEVEL: f32 = 5.0;
const MEETS: f32 = 9.0;

/// Where it's level further out, for what stands there: from, to (metres along, and before the start
/// line they're negative), the side, and how far from the middle.
const YARDS: [(f32, f32, Side, f32); 3] = [
    // The main stand, and the pits with their garages: as far as no other part of the lap is nearer.
    (-330.0, 340.0, Side::Left, 42.0),
    (-330.0, 230.0, Side::Right, 50.0),
    // Where visitors park behind the stand.
    (-150.0, 150.0, Side::Left, 84.0),
];
/// Metres along, before and after that, in which it narrows again.
const OPENS: f32 = 50.0;

/// Every metre or so.
#[derive(Clone, Copy, Default)]
struct Sample {
    /// x and z.
    at: Vec2,
    y: f32,
    heading: f32,
    curvature: f32,
    grade: f32,
    half: f32,
    /// The bend as somebody sees it who builds its edges: the curvature, evened out.
    bend: f32,
}

/// As far as the lap has a say in the land beside the long road.
const PAST: f32 = 290.0;

/// What lies beside the asphalt, left and right.
#[derive(Clone, Copy, Debug)]
pub struct Edges {
    /// How wide the kerb is, metres; 0 on a straight.
    pub kerb: [f32; 2],
    /// How much of a bed of gravel there is, 0 to 1, from [`GRAVEL`] on: outside of bends.
    pub gravel: [f32; 2],
    /// What both come from: how the track bends there, evened out, 1/m, to the right.
    pub bend: f32,
}

/// A kerb's full width.
const KERB: f32 = 1.3;
/// It rises outwards, this high, and falls again behind. Each of its slabs, a metre long, stands out
/// a little before the next: a wheel on it hums. Metres.
const RISES: f32 = 0.05;
const FALLS: f32 = 0.3;
const HUMS: f32 = 0.004;
/// Behind it lie stones with holes for the grass, so many times as wide. As hard as the road.
const STONES: f32 = 3.5 / KERB;
/// Where a gravel bed begins and ends, metres past the asphalt.
pub const GRAVEL: (f32, f32) = (6.0, 24.0);

pub struct Lap {
    samples: Vec<Sample>,
    /// From one sample to the next, metres.
    step: f32,
    land: Land,
    near: Near,
    /// How much further out than elsewhere the rail stands, left and right.
    wider: Vec<[f32; 2]>,
    walls: Vec<[Option<Solid>; 2]>,
}

impl Lap {
    pub fn new() -> Self {
        let (line, step) = even(&middle(include_str!("../lap/line.csv")));
        let land = Land::read(include_str!("../lap/land.txt"), line[0].0);
        let samples = measure(&line, step, &land);
        let near = Near::new(&samples.iter().map(|p| p.at).collect::<Vec<_>>(), PAST);
        let mut lap = Self {
            samples,
            step,
            land,
            near,
            wider: vec![],
            walls: vec![],
        };
        lap.wider = lap.room();
        lap.walls = lap.walls();
        lap
    }

    /// Once round, metres.
    pub fn length(&self) -> f32 {
        self.samples.len() as f32 * self.step
    }

    fn sample(&self, s: f32) -> Sample {
        let n = self.samples.len();
        let u = s.rem_euclid(self.length()) / self.step;
        let i = (u as usize).min(n - 1);
        let t = u - i as f32;
        let (a, b) = (&self.samples[i], &self.samples[(i + 1) % n]);
        let (t2, t3) = (t * t, t * t * t);
        let (da, db) = (way(a.heading) * self.step, way(b.heading) * self.step);
        let (pa, pb) = (3.0 * t2 - 2.0 * t3, t3 - 2.0 * t2 + t);
        Sample {
            at: a.at + (b.at - a.at) * pa + da * pb + db * (t3 - t2),
            y: a.y + (b.y - a.y) * pa + (a.grade * pb + b.grade * (t3 - t2)) * self.step,
            heading: a.heading + turn(b.heading - a.heading) * t,
            curvature: lerp(a.curvature, b.curvature, t),
            grade: lerp(a.grade, b.grade, t),
            half: lerp(a.half, b.half, t),
            bend: lerp(a.bend, b.bend, t),
        }
    }

    pub fn at(&self, s: f32) -> Frame {
        let p = self.sample(s);
        let bank = bank(p.curvature);
        let way = way(p.heading);
        let flat = Vec3::new(way.x, 0.0, way.y);
        let fwd = (flat + Vec3::Y * p.grade).normalize();
        let right = (Vec3::new(-flat.z, 0.0, flat.x) - Vec3::Y * bank).normalize();
        Frame {
            pos: Vec3::new(p.at.x, p.y, p.at.y),
            fwd,
            right,
            up: right.cross(fwd).normalize(),
            curvature: p.curvature,
            grade: p.grade,
            bank,
            half_width: p.half,
        }
    }

    pub fn edges(&self, s: f32) -> Edges {
        edges(self.sample(s).bend)
    }

    /// Metres along, from 0 to the lap's length, and to the right of the middle.
    pub fn nearest(&self, x: f32, z: f32) -> (f32, f32) {
        let place = Vec2::new(x, z);
        let n = self.samples.len();
        let far = |i: usize| self.samples[i % n].at.distance_squared(place);
        let guess = self.near.guess(place, far);
        let best = (guess + n - 9..=guess + n + 9)
            .min_by(|&a, &b| far(a).total_cmp(&far(b)))
            .unwrap_or(guess);
        let first = (best % n) as f32 * self.step;
        let (mut s, mut lateral) = (first, 0.0);
        for _ in 0..4 {
            let p = self.sample(s);
            let way = way(p.heading);
            let off = place - p.at;
            lateral = off.dot(Vec2::new(-way.y, way.x));
            // On the inside of a bend, a step along the middle covers less ground.
            let along = off.dot(way) / (1.0 - lateral * p.curvature).max(0.3);
            s = (s + along).clamp(first - 2.0, first + 2.0);
            if along.abs() < 1e-4 {
                break;
            }
        }
        (s.rem_euclid(self.length()), lateral)
    }

    /// How far from the middle it's level to this side.
    fn level(&self, s: f32, half: f32, side: f32) -> f32 {
        let length = self.length();
        let s = if s > length * 0.5 { s - length } else { s };
        let yards = YARDS.iter().filter(|yard| yard.2.sign() == side);
        yards.fold(half + LEVEL, |level, &(from, to, _, wide)| {
            let open = smoothstep(from - OPENS, from, s) * (1.0 - smoothstep(to, to + OPENS, s));
            level + (wide - level).max(0.0) * open
        })
    }

    fn section(&self, x: f32, z: f32) -> (f32, f32, f32, Sample) {
        let (s, lateral) = self.nearest(x, z);
        let p = self.sample(s);
        let level = self.level(s, p.half, lateral.signum());
        let t = smoothstep(level, level + MEETS, lateral.abs());
        let made = p.y - bank(p.curvature) * lateral.clamp(-p.half - LEVEL, p.half + LEVEL);
        let made = made + RISES * on_kerb(&p, lateral);
        let height = match t {
            0.0 => made,
            1.0 => self.land.height(x, z),
            t => lerp(made, self.land.height(x, z), t),
        };
        (height + Bank::up(s, lateral), s, lateral, p)
    }

    pub fn height(&self, x: f32, z: f32) -> f32 {
        self.section(x, z).0
    }

    pub fn ground(&self, x: f32, z: f32) -> Ground {
        let (height, s, lateral, p) = self.section(x, z);
        let kerb = on_kerb(&p, lateral);
        let height = height + HUMS * kerb * (std::f32::consts::TAU * s).sin();
        let out = lateral.abs() - p.half;
        let normal = if out < LEVEL - 0.3 && !(-0.2..KERB + FALLS + 0.2).contains(&out) {
            self.at(s).up
        } else {
            const E: f32 = 0.3;
            let here = self.height(x, z);
            let dx = self.height(x + E, z) - here;
            let dz = self.height(x, z + E) - here;
            Vec3::new(-dx, E, -dz).normalize()
        };
        Ground {
            height,
            normal,
            surface: surface(&p, lateral),
            way: crate::Way::Lap,
            s,
            lateral,
        }
    }
}

impl Default for Lap {
    fn default() -> Self {
        Self::new()
    }
}

fn edges(bend: f32) -> Edges {
    let kerb = KERB * smoothstep(0.0022, 0.0042, bend.abs());
    // A bend to the right has its outside on the left.
    let gravel = |out: f32| smoothstep(0.0045, 0.0085, bend * out);
    Edges {
        kerb: [kerb; 2],
        gravel: [gravel(1.0), gravel(-1.0)],
        bend,
    }
}

/// How high on a kerb that is: 0 beside it, 1 on its ridge.
fn on_kerb(p: &Sample, lateral: f32) -> f32 {
    let out = lateral.abs() - p.half;
    if !(0.0..KERB + FALLS).contains(&out) {
        return 0.0;
    }
    let up = (out / KERB).min((KERB + FALLS - out) / FALLS);
    up * edges(p.bend).kerb[usize::from(lateral > 0.0)] / KERB
}

fn surface(p: &Sample, lateral: f32) -> Surface {
    let side = usize::from(lateral > 0.0);
    let out = lateral.abs() - p.half;
    let edges = edges(p.bend);
    if out <= edges.kerb[side] * (1.0 + STONES) {
        Surface::Asphalt
    } else if edges.gravel[side] > 0.5 && (GRAVEL.0..GRAVEL.1).contains(&out) {
        Surface::Gravel
    } else {
        Surface::Grass
    }
}

/// Which way a heading goes: 0 is -Z, and it grows to the right.
fn way(heading: f32) -> Vec2 {
    Vec2::new(heading.sin(), -heading.cos())
}

/// The same turn, the short way round.
fn turn(by: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    (by + PI).rem_euclid(TAU) - PI
}

/// Drop per metre to the right. A race track leans less than a country road.
fn bank(curvature: f32) -> f32 {
    (curvature * 2.5).clamp(-0.045, 0.045)
}

/// What `of` is at `i` and round it, softly: a closed line has no ends.
fn soft<T>(count: usize, i: usize, reach: i32, of: impl Fn(usize) -> T) -> T
where
    T: std::ops::Mul<f32, Output = T> + std::iter::Sum,
{
    let weight = |d: i32| (1.0 - (d as f32 / (reach + 1) as f32).powi(2)).powi(2);
    let all: f32 = (-reach..=reach).map(weight).sum();
    (-reach..=reach)
        .map(|d| of((i as i32 + d).rem_euclid(count as i32) as usize) * (weight(d) / all))
        .sum()
}

/// The asphalt's middle and half its width, from the file's line, which doesn't lie quite in the middle.
fn middle(file: &str) -> Vec<(Vec2, f32)> {
    let rows: Vec<[f32; 4]> = file
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
        .map(|line| {
            let mut numbers = line.split(',').map(|n| n.trim().parse().expect("a number"));
            std::array::from_fn(|_| numbers.next().expect("four numbers"))
        })
        .collect();
    let n = rows.len();
    // East is +X, and north is -Z.
    let at = |i: usize| Vec2::new(rows[i][0], -rows[i][1]);
    (0..n)
        .map(|i| {
            let way = (at((i + 1) % n) - at((i + n - 1) % n)).normalize();
            let sides = soft(n, i, 6, |j| Vec2::new(rows[j][2], rows[j][3]));
            let right = Vec2::new(-way.y, way.x);
            let half = ((sides.x + sides.y) * 0.5).max(NARROWEST);
            (at(i) + right * (sides.x - sides.y) * 0.5, half)
        })
        .collect()
}

/// The same line with a point about every metre, and how far apart they are.
fn even(points: &[(Vec2, f32)]) -> (Vec<(Vec2, f32)>, f32) {
    const FINE: usize = 16;
    let n = points.len();
    let mut fine = Vec::with_capacity(n * FINE + 1);
    for i in 0..n {
        let [a, b, c, d] = [n - 1, 0, 1, 2].map(|k| points[(i + k) % n]);
        for k in 0..FINE {
            let t = k as f32 / FINE as f32;
            fine.push((curve([a.0, b.0, c.0, d.0], t), lerp(b.1, c.1, t)));
        }
    }
    fine.push(fine[0]);
    let mut lengths = vec![0.0f32];
    for pair in fine.windows(2) {
        lengths.push(lengths[lengths.len() - 1] + pair[0].0.distance(pair[1].0));
    }
    let length = lengths[lengths.len() - 1];
    let count = length.round() as usize;
    let step = length / count as f32;
    let mut i = 0;
    let line = (0..count)
        .map(|k| {
            let s = k as f32 * step;
            while lengths[i + 1] < s {
                i += 1;
            }
            let t = (s - lengths[i]) / (lengths[i + 1] - lengths[i]).max(1e-6);
            (
                fine[i].0.lerp(fine[i + 1].0, t),
                lerp(fine[i].1, fine[i + 1].1, t),
            )
        })
        .collect();
    (line, step)
}

/// Through the two in the middle, with no corners (Catmull and Rom's).
fn curve([a, b, c, d]: [Vec2; 4], t: f32) -> Vec2 {
    let (t2, t3) = (t * t, t * t * t);
    (b * 2.0
        + (c - a) * t
        + (a * 2.0 - b * 5.0 + c * 4.0 - d) * t2
        + (b * 3.0 - a - c * 3.0 + d) * t3)
        * 0.5
}

fn measure(line: &[(Vec2, f32)], step: f32, land: &Land) -> Vec<Sample> {
    let n = line.len();
    let at: Vec<Vec2> = (0..n).map(|i| soft(n, i, 5, |j| line[j].0)).collect();
    let (after, before) = (|i: usize| (i + 1) % n, |i: usize| (i + n - 1) % n);
    let heading: Vec<f32> = (0..n)
        .map(|i| {
            let way = at[after(i)] - at[before(i)];
            way.x.atan2(-way.y)
        })
        .collect();
    let bend = |i: usize| turn(heading[after(i)] - heading[before(i)]) / (2.0 * step);
    // The land is only known every 60 m, and nobody builds a race track over every hump of it.
    let high: Vec<f32> = at.iter().map(|p| land.height(p.x, p.y)).collect();
    let y: Vec<f32> = (0..n).map(|i| soft(n, i, 180, |j| high[j])).collect();
    (0..n)
        .map(|i| Sample {
            at: at[i],
            y: y[i],
            heading: heading[i],
            curvature: soft(n, i, 5, bend),
            grade: (y[after(i)] - y[before(i)]) / (2.0 * step),
            half: line[i].1,
            bend: soft(n, i, 28, bend),
        })
        .collect()
}
