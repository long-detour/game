//! Where the road goes, from the steps in a mile's file.

use crate::{
    MILE,
    mile::{Mile, Step},
    noise::{lerp, smoothstep},
};

pub const STEP: f32 = 1.0;
pub const COUNT: usize = 1611;

#[derive(Clone, Copy, Default)]
pub struct Sample {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub heading: f32,
    pub curvature: f32,
    pub grade: f32,
}

/// Pieces of road whose curvature goes evenly from one value to another: (length, from, to).
fn pieces(mile: &Mile) -> Vec<(f32, f32, f32)> {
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
    pieces
}

/// Walks the route, and writes down where it is each metre.
pub fn trace(mile: &Mile) -> Vec<Sample> {
    let pieces = pieces(mile);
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
pub fn hermite(samples: &[Sample], s: f32) -> Sample {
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
