//! Looks at every car there is, from all sides. Add a new one to `cars`.

use super::{
    camper,
    coupe::{self, Shapes},
    shape::Shape,
};
use bevy::prelude::*;
use std::{
    collections::{HashMap, HashSet},
    f32::consts::TAU,
};

fn cars() -> [(&'static str, Shapes); 2] {
    [("coupe", coupe::build(true)), ("camper", camper::build())]
}

/// All of a car that one can't look through, with its doors shut, in its place.
fn solid(car: &Shapes) -> Vec<(&'static str, Shape)> {
    let car = car.shut();
    let matte = car.dull();
    let mut parts = vec![
        ("paint", car.paint),
        ("chrome", car.chrome),
        ("matte", matte),
        ("tail", car.tail),
        ("bulbs", car.bulbs),
        ("amber", car.amber),
        ("lens", car.lens),
        ("cream", car.cream),
        ("steering wheel", car.wheel),
    ];
    for (bumper, at) in car.bumpers.iter().zip(coupe::BUMPERS) {
        let mut bumper = bumper.clone();
        for p in &mut bumper.positions {
            *p = (Vec3::from(*p) + at).to_array();
        }
        parts.push(("bumper", bumper));
    }
    parts
}

fn triangles(shape: &Shape) -> impl Iterator<Item = [Vec3; 3]> {
    let corner = |i: u32| Vec3::from(shape.positions[i as usize]);
    let all = shape.indices.as_chunks::<3>().0.iter();
    all.map(move |triangle| triangle.map(corner))
}

/// What's nearest in one spot of a picture, and whether it's seen from behind.
type Seen = HashMap<[i32; 2], (f32, bool, &'static str)>;

fn across(from: Vec3) -> (Vec3, Vec3) {
    let right = Vec3::Y.cross(from).normalize();
    (right, from.cross(right))
}

/// Metres from one spot of a picture to the next.
const STEP: f32 = 0.01;

/// A picture from far away.
fn look(parts: &[(&'static str, Shape)], from: Vec3) -> Seen {
    let (right, up) = across(from);
    let mut seen = Seen::new();
    for (name, shape) in parts {
        for triangle in triangles(shape) {
            let flat = triangle.map(|p| Vec3::new(p.dot(right), p.dot(up), p.dot(from)));
            fill(&mut seen, name, flat);
        }
    }
    seen
}

fn fill(seen: &mut Seen, name: &'static str, [a, b, c]: [Vec3; 3]) {
    let area = (b - a).truncate().perp_dot((c - a).truncate());
    if area.abs() < 1e-10 {
        return;
    }
    let low = (a.min(b).min(c) / STEP).ceil().as_ivec3();
    let high = (a.max(b).max(c) / STEP).floor().as_ivec3();
    for x in low.x..=high.x {
        for y in low.y..=high.y {
            let p = Vec2::new(x as f32, y as f32) * STEP;
            let part =
                |from: Vec3, to: Vec3| (to - from).truncate().perp_dot(p - from.truncate()) / area;
            let (u, v, w) = (part(b, c), part(c, a), part(a, b));
            if u < 0.0 || v < 0.0 || w < 0.0 {
                continue;
            }
            let near = a.z * u + b.z * v + c.z * w;
            let spot = seen.entry([x, y]).or_insert((f32::MIN, false, name));
            if near > spot.0 {
                // The matte parts are drawn from both sides.
                let both = ["matte", "steering wheel"].contains(&name);
                *spot = (near, area < 0.0 && !both, name);
            }
        }
    }
}

/// Where somebody can stand: all round it, at the height of their knees, their eyes and above.
fn places() -> impl Iterator<Item = Vec3> {
    [0.05f32, 0.35, 0.9].into_iter().flat_map(|up| {
        (0..12).map(move |i| {
            let (sin, cos) = (TAU * (i as f32 + 0.3) / 12.0).sin_cos();
            Vec3::new(cos * up.cos(), up.sin(), sin * up.cos())
        })
    })
}

/// How many spots there are, and where they show the back of something, by part and place.
type Backs = (usize, HashMap<(&'static str, IVec3), usize>);

/// `through` the windows, or past them.
fn backs(car: &Shapes, through: bool) -> Backs {
    let parts = solid(car);
    let mut glass = car.shut().glass;
    glass.join(&car.quarter);
    let panes = [("glass", glass)];
    let (mut all, mut backs) = (0, HashMap::new());
    for from in places() {
        let (right, up) = across(from);
        let windows = look(&panes, from);
        for (at, &(near, back, part)) in &look(&parts, from) {
            if windows.get(at).is_some_and(|pane| pane.0 > near) != through {
                continue;
            }
            all += 1;
            if back {
                let p = (right * at[0] as f32 + up * at[1] as f32) * STEP + from * near;
                *backs
                    .entry((part, (p * 5.0).round().as_ivec3()))
                    .or_default() += 1;
            }
        }
    }
    (all, backs)
}

/// Most surfaces are only drawn from the front. Where one sees the back of one, there's a hole: one
/// looks right through the car. A few are left at edges thinner than a spot.
#[test]
fn nobody_looks_through_a_hole() {
    for (name, car) in cars() {
        for (through, how, most) in [
            (false, "from outside", 0.002),
            (true, "through a window", 0.02),
        ] {
            let (all, backs) = backs(&car, through);
            let share = backs.values().sum::<usize>() as f32 / all as f32;
            println!("{name}, {how}: {:.2}% shows a back", share * 100.0);
            let mut worst: Vec<_> = backs.into_iter().collect();
            worst.sort_by_key(|&(_, spots)| std::cmp::Reverse(spots));
            let worst: Vec<String> = worst
                .iter()
                .take(8)
                .map(|((part, at), _)| format!("{part} near {}", at.as_vec3() / 5.0))
                .collect();
            assert!(
                share < most,
                "The {name} has holes {how}. Close them, or put something behind them: {worst:#?}"
            );
        }
    }
}

/// The places a car's metal is in, `NEAR` metres wide.
fn filled(car: &Shapes) -> HashMap<IVec3, &'static str> {
    let mut metal = HashMap::new();
    for (part, shape) in solid(car) {
        for [a, b, c] in triangles(&shape) {
            let (b, c) = (b - a, c - a);
            let n = (b.length().max(c.length()) / (NEAR * 0.5)).ceil().max(1.0) as i32;
            for i in 0..=n {
                for k in 0..=n - i {
                    let at = a + (b * i as f32 + c * k as f32) / n as f32;
                    metal.entry((at / NEAR).floor().as_ivec3()).or_insert(part);
                }
            }
        }
    }
    metal
}
const NEAR: f32 = 0.02;

#[test]
fn every_part_is_held_by_another() {
    for (name, car) in cars() {
        let metal = filled(&car);
        let mut left: HashSet<IVec3> = metal.keys().copied().collect();
        let mut pieces = vec![];
        while let Some(&first) = left.iter().next() {
            left.remove(&first);
            let (mut next, mut size) = (vec![first], 1);
            while let Some(at) = next.pop() {
                for i in 0..27 {
                    let by = at + IVec3::new(i % 3, i / 3 % 3, i / 9) - 1;
                    if left.remove(&by) {
                        next.push(by);
                        size += 1;
                    }
                }
            }
            pieces.push((size, first));
        }
        pieces.sort_by_key(|piece| std::cmp::Reverse(piece.0));
        let loose: Vec<String> = pieces[1..]
            .iter()
            .map(|(_, at)| format!("{} near {}", metal[at], at.as_vec3() * NEAR))
            .collect();
        assert!(
            loose.is_empty(),
            "In the {name} these hang in the air: {loose:#?}"
        );
    }
}

/// Or it's dark in the sun.
#[test]
fn light_falls_on_the_side_one_sees() {
    for (name, car) in cars() {
        for (part, shape) in solid(&car) {
            let normal = |i: u32| Vec3::from(shape.normals[i as usize]);
            let corners = shape.indices.as_chunks::<3>().0;
            let wrong = triangles(&shape)
                .zip(corners)
                .filter(|([a, b, c], corners)| {
                    let out: Vec3 = corners.map(normal).iter().sum();
                    (b - a).cross(c - a).dot(out) < -1e-7
                });
            let (wrong, all) = (wrong.count(), corners.len());
            assert!(
                wrong * 100 <= all,
                "{wrong} of {all} triangles of the {name}'s {part} face away from their normals"
            );
        }
    }
}

#[test]
fn a_coupe_that_stays_shut_looks_the_same() {
    let corners = |opens| {
        let shut = coupe::build(opens).shut();
        [shut.dull(), shut.paint, shut.chrome, shut.glass].map(|shape| shape.positions)
    };
    assert!(corners(true) == corners(false));
}
