//! The side road: from the long road up to the gate behind the race track's main stand.

pub mod signs;
pub(crate) mod woods;

pub use woods::wooded;

use crate::{Frame, Ground, Surface, Way, lap::near::Near, noise::lerp, noise::smoothstep};
use glam::{Vec2, Vec3};

/// Where it leaves the long road, metres along that.
pub(crate) const LEAVES: f32 = 2870.0;
/// Its bends, x and z in the world, from there to the gate. The cheapest way over the land, looked for
/// by a program: as short and as flat as it goes, without coming near the track.
const BENDS: [(f32, f32); 18] = [
    (-100.0, -2720.0),
    (-190.0, -2750.0),
    (-280.0, -2780.0),
    (-370.0, -2770.0),
    (-460.0, -2740.0),
    (-560.0, -2700.0),
    (-660.0, -2650.0),
    (-760.0, -2600.0),
    (-860.0, -2540.0),
    (-950.0, -2480.0),
    (-1000.0, -2380.0),
    (-1030.0, -2290.0),
    (-1070.0, -2190.0),
    (-1150.0, -2140.0),
    (-1250.0, -2100.0),
    (-1360.0, -2090.0),
    (-1455.0, -2070.0),
    (-1510.0, -2015.0),
];
/// Narrower than the long road.
pub const HALF: f32 = 3.2;
const SHOULDER: f32 = 1.0;
/// It follows the land evened out over this much to both sides, metres.
const EVEN: i32 = 60;
/// At both ends it comes to the height of what it meets, over so many metres.
const MEETS: f32 = 70.0;
/// Where the long road's own asphalt and gravel end, it begins.
const MOUTH: (f32, f32) = (4.4, 6.0);

#[derive(Clone, Copy)]
struct Sample {
    at: Vec2,
    y: f32,
}

pub(crate) struct SideRoad {
    /// Every metre.
    samples: Vec<Sample>,
    near: Near,
    low: Vec2,
    high: Vec2,
}

/// What the land is where the side road has a say.
struct Here {
    s: f32,
    lateral: f32,
    /// How high it would be as road, and how much of that it is, 0 to 1.
    made: f32,
    share: f32,
}

impl SideRoad {
    /// From `start`, x and z in the middle of the long road, to `gate`: each a place, and the gate's with the way
    /// one drives in. `land` is how high it is without it.
    pub fn new(start: Vec2, gate: (Vec3, Vec2), land: impl Fn(Vec2) -> f32) -> Self {
        let end = Vec2::new(gate.0.x, gate.0.z);
        let mut line = vec![start];
        line.extend(BENDS.map(|(x, z)| Vec2::new(x, z)));
        line.extend([end - gate.1 * 90.0, end - gate.1 * 40.0, end]);
        let line = even(&rounded(line));
        let n = line.len() as i32;
        let own: Vec<f32> = line.iter().map(|&p| land(p)).collect();
        // As high as the long road's edge, which may lean.
        let edge = own[MOUTH.0 as usize];
        let samples = (0..n).map(|i| {
            let (from, to) = ((i - EVEN).max(0), (i + EVEN).min(n - 1));
            let all: f32 = (from..=to).map(|k| own[k as usize]).sum();
            let y = all / (to - from + 1) as f32;
            let y = lerp(edge, y, smoothstep(0.0, MEETS, i as f32));
            let y = lerp(gate.0.y, y, smoothstep(0.0, MEETS, (n - 1 - i) as f32));
            Sample {
                at: line[i as usize],
                y,
            }
        });
        let samples: Vec<_> = samples.collect();
        let (low, high) = line
            .iter()
            .fold((end, end), |(low, high), &p| (low.min(p), high.max(p)));
        Self {
            near: Near::new(&line, 70.0),
            samples,
            low: low - 66.0,
            high: high + 66.0,
        }
    }

    pub fn length(&self) -> f32 {
        (self.samples.len() - 1) as f32
    }

    fn sample(&self, s: f32) -> Sample {
        let s = s.clamp(0.0, self.length());
        let i = (s as usize).min(self.samples.len() - 2);
        let (a, b, t) = (self.samples[i], self.samples[i + 1], s - i as f32);
        Sample {
            at: a.at.lerp(b.at, t),
            y: lerp(a.y, b.y, t),
        }
    }

    /// Which way it goes there, and how steeply, over some metres.
    fn way(&self, s: f32) -> (Vec2, f32) {
        let s = s.clamp(2.0, self.length() - 2.0);
        let (a, b) = (self.sample(s - 2.0), self.sample(s + 2.0));
        let far = a.at.distance(b.at);
        ((b.at - a.at) / far, (b.y - a.y) / far)
    }

    pub fn at(&self, s: f32) -> Frame {
        let p = self.sample(s);
        let (way, grade) = self.way(s);
        let (before, after) = (self.way(s - 6.0).0, self.way(s + 6.0).0);
        let flat = Vec3::new(way.x, 0.0, way.y);
        let fwd = (flat + Vec3::Y * grade).normalize();
        let right = Vec3::new(-way.y, 0.0, way.x);
        Frame {
            pos: Vec3::new(p.at.x, p.y, p.at.y),
            fwd,
            right,
            up: right.cross(fwd).normalize(),
            curvature: before.perp_dot(after) / 12.0,
            grade,
            bank: 0.0,
            half_width: HALF,
        }
    }

    pub fn nearest(&self, place: Vec2) -> (f32, f32) {
        let far = |i: usize| self.samples[i].at.distance_squared(place);
        let guess = self.near.guess(place, far);
        let (from, to) = (
            guess.saturating_sub(9),
            (guess + 9).min(self.samples.len() - 1),
        );
        let best = (from..=to).min_by(|&a, &b| far(a).total_cmp(&far(b)));
        let mut s = best.unwrap_or(guess) as f32;
        for _ in 0..3 {
            let along = (place - self.sample(s).at).dot(self.way(s).0);
            s = (s + along).clamp(0.0, self.length());
        }
        let off = place - self.sample(s).at;
        let side = self.way(s).0.perp_dot(off).signum();
        (s, off.length() * side)
    }

    /// `land` is the land there without it, and `from_long` how far left of the long road's middle it is.
    fn here(&self, place: Vec2, land: f32, from_long: impl Fn() -> f32) -> Option<Here> {
        if place.cmplt(self.low).any() || place.cmpgt(self.high).any() {
            return None;
        }
        let (s, lateral) = self.nearest(place);
        let level = HALF + SHOULDER;
        let made = self.sample(s).y;
        // The more there is to dig or to pile up, the further out.
        let room = (10.0 + (land - made).abs() * 2.6).min(60.0);
        let share = 1.0 - smoothstep(level, level + room, lateral.abs());
        // Only its first metres are near the long road, so only there it's asked.
        let share = share * mouth(s, from_long);
        (share > 0.0).then_some(Here {
            s,
            lateral,
            made,
            share,
        })
    }

    pub fn height(&self, place: Vec2, land: f32, from_long: impl Fn() -> f32) -> f32 {
        let here = self.here(place, land, from_long);
        here.map_or(land, |here| lerp(land, here.made, here.share))
    }

    /// `height` is the whole land's, for the slope.
    pub fn ground(
        &self,
        place: Vec2,
        other: Ground,
        from_long: impl Fn() -> f32,
        height: impl Fn(Vec2) -> f32,
    ) -> Ground {
        let Some(here) = self.here(place, other.height, &from_long) else {
            return other;
        };
        let y = lerp(other.height, here.made, here.share);
        const E: f32 = 0.3;
        let dx = height(place + Vec2::X * E) - y;
        let dz = height(place + Vec2::Y * E) - y;
        let ground = Ground {
            height: y,
            normal: Vec3::new(-dx, E, -dz).normalize(),
            ..other
        };
        let out = here.lateral.abs();
        // Between the long road's edge and its own first metres there's asphalt too.
        if other.surface == Surface::Asphalt {
            return ground;
        }
        if out > HALF + SHOULDER {
            // Past the gravel it's still beside this road, unless another one is nearer.
            return if out < other.lateral.abs() {
                Ground {
                    way: Way::Side,
                    s: here.s,
                    lateral: here.lateral,
                    ..ground
                }
            } else {
                ground
            };
        }
        Ground {
            surface: if out <= HALF {
                Surface::Asphalt
            } else {
                Surface::Gravel
            },
            way: Way::Side,
            s: here.s,
            lateral: here.lateral,
            ..ground
        }
    }
}

/// How much it may change the land, `s` metres along: nothing where the long road lies, or across it.
/// `from_long` counts from that one's middle to the left, where this one leaves.
fn mouth(s: f32, from_long: impl Fn() -> f32) -> f32 {
    if s > 90.0 {
        1.0
    } else {
        smoothstep(MOUTH.0, MOUTH.1, from_long())
    }
}

/// Corners cut until they're bends. Both ends stay where they are.
fn rounded(mut line: Vec<Vec2>) -> Vec<Vec2> {
    for _ in 0..5 {
        let mut next = vec![line[0]];
        for pair in line.windows(2) {
            next.push(pair[0].lerp(pair[1], 0.25));
            next.push(pair[0].lerp(pair[1], 0.75));
        }
        next.push(line[line.len() - 1]);
        line = next;
    }
    line
}

/// The same line with a point every metre.
fn even(line: &[Vec2]) -> Vec<Vec2> {
    let mut points = vec![line[0]];
    let mut left = 1.0;
    for pair in line.windows(2) {
        let far = pair[0].distance(pair[1]);
        let mut at = left;
        while at <= far {
            points.push(pair[0].lerp(pair[1], at / far));
            at += 1.0;
        }
        left = at - far;
    }
    points
}
