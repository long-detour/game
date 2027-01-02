//! Where the race track fits beside the long road: `cargo run --release --example room > room.ppm`
//!
//! It lays the lap beside every part of the road, on both sides and turned every way, and compares the
//! land of both round the lap's edge. Inside, the lap brings its own. The picture shows the best place.

use glam::{Vec2, vec2};
use road::{MILE, Road};

/// Metres between the places it looks at.
const GRID: f32 = 20.0;
/// How far out from the lap its own land goes, and how wide the strip is where one passes into the other.
const OWN: f32 = 110.0;
const SEAM: f32 = 160.0;
/// How far the lap's own land stays from the road's middle, at least: some wood has to be between.
const WOOD: f32 = 180.0;
const WIDE: f32 = 2400.0;

struct World {
    heights: Vec<f32>,
    wet: Vec<bool>,
    columns: i32,
    rows: i32,
    long: f32,
    rise: f32,
    road: Vec<Vec2>,
}

impl World {
    fn new(road: &Road) -> Self {
        let many = road.len() as i64;
        let start = road.placed(many).origin;
        let (long, rise) = (-start.z, start.y);
        let (columns, rows) = ((2.0 * WIDE / GRID) as i32, (long / GRID) as i32);
        let (mut heights, mut wet) = (vec![], vec![]);
        for row in 0..rows {
            for column in 0..columns {
                let (x, z) = (column as f32 * GRID - WIDE, -(row as f32) * GRID);
                let y = road.height(x, z);
                let water = road.placed(road.index_of(z)).water();
                heights.push(y);
                wet.push(water.is_some_and(|w| y < w + 0.5));
            }
        }
        let steps = (many as f32 * MILE / GRID) as i32;
        let road = (-50..steps + 50).map(|i| {
            let p = road.at(i as f32 * GRID).pos;
            vec2(p.x, p.z)
        });
        Self {
            heights,
            wet,
            columns,
            rows,
            long,
            rise,
            road: road.collect(),
        }
    }

    /// Height there, and whether it's under water. The road repeats, and climbs a little each time.
    fn at(&self, p: Vec2) -> Option<(f32, bool)> {
        let lap = (-p.y / self.long).floor();
        let column = ((p.x + WIDE) / GRID).round() as i32;
        let row = (((-p.y - lap * self.long) / GRID) as i32).min(self.rows - 1);
        if !(0..self.columns).contains(&column) {
            return None;
        }
        let i = (row * self.columns + column) as usize;
        Some((self.heights[i] + lap * self.rise, self.wet[i]))
    }

    fn from_road(&self, p: Vec2) -> f32 {
        let all = self.road.iter().map(|r| r.distance_squared(p));
        all.fold(f32::MAX, f32::min).sqrt()
    }
}

/// A place of the lap's own: where, how high, and how far from its asphalt.
struct Spot {
    at: Vec2,
    y: f32,
    out: f32,
}

struct Fit {
    score: f32,
    middle: Vec2,
    turn: f32,
    up: f32,
    worst: f32,
    near: f32,
}

fn spots(track: &Road) -> (Vec2, Vec<Spot>) {
    let lap = track.lap().expect("a lap");
    let line: Vec<Vec2> = (0..(lap.length() / GRID) as i32)
        .map(|i| lap.at(i as f32 * GRID).pos)
        .map(|p| vec2(p.x, p.z))
        .collect();
    let low = line.iter().copied().reduce(Vec2::min).unwrap();
    let high = line.iter().copied().reduce(Vec2::max).unwrap();
    let middle = (low + high) * 0.5;
    let edge = OWN + SEAM;
    let (from, size) = (low - edge, high - low + 2.0 * edge);
    let mut all = vec![];
    for i in 0..(size.x / GRID) as i32 {
        for j in 0..(size.y / GRID) as i32 {
            let p = from + vec2(i as f32, j as f32) * GRID;
            let near = line.iter().map(|q| q.distance_squared(p));
            let out = near.fold(f32::MAX, f32::min).sqrt();
            if out < edge {
                all.push(Spot {
                    at: p - middle,
                    y: lap.height(p.x, p.y),
                    out,
                });
            }
        }
    }
    eprintln!(
        "the lap is {:.0} by {:.0} m, {} places",
        high.x - low.x,
        high.y - low.y,
        all.len()
    );
    (middle, all)
}

fn fit(world: &World, spots: &[Spot], middle: Vec2, turn: f32) -> Option<Fit> {
    let way = Vec2::from_angle(turn);
    let (mut gaps, mut near) = (vec![], f32::MAX);
    for spot in spots.iter().step_by(3) {
        let p = middle + way.rotate(spot.at);
        let (y, wet) = world.at(p)?;
        if wet {
            return None;
        }
        if spot.out > OWN - GRID {
            gaps.push(y - spot.y);
        }
        if spot.out < OWN {
            near = near.min(world.from_road(p));
            if near < WOOD {
                return None;
            }
        }
    }
    gaps.sort_by(f32::total_cmp);
    let up = gaps[gaps.len() / 2];
    let off = |part: f32| {
        let mut off: Vec<_> = gaps.iter().map(|g| (g - up).abs()).collect();
        off.sort_by(f32::total_cmp);
        off[((off.len() - 1) as f32 * part) as usize]
    };
    let (usual, worst) = (off(0.5), off(0.95));
    Some(Fit {
        // Nobody wants to drive far through the wood to it, either.
        score: usual + worst + (near - WOOD) * 0.02,
        middle,
        turn,
        up,
        worst,
        near,
    })
}

fn main() {
    let world = World::new(&Road::default());
    let (_, spots) = spots(&Road::track());
    let turns = 24;
    let mut best: Vec<Fit> = vec![];
    for row in 0..(world.long / 80.0) as i32 {
        for column in -18..=18 {
            let middle = vec2(column as f32 * 80.0, -(row as f32) * 80.0);
            let all = (0..turns).filter_map(|i| {
                let turn = i as f32 / turns as f32 * std::f32::consts::TAU;
                fit(&world, &spots, middle, turn)
            });
            best.extend(all.min_by(|a, b| a.score.total_cmp(&b.score)));
        }
    }
    best.sort_by(|a, b| a.score.total_cmp(&b.score));
    eprintln!("{} places where it fits", best.len());
    for f in best.iter().take(12) {
        eprintln!(
            "mile {:.2}, {:5.0} m {}: turned {:3.0}°, its start line {:4.0} m up, land off by {:3.0} m at the worst twentieth, {:3.0} m from the road",
            -f.middle.y / world.long * 4.0,
            f.middle.x.abs(),
            if f.middle.x < 0.0 { "left" } else { "right" },
            f.turn.to_degrees(),
            f.up,
            f.worst,
            f.near,
        );
    }
    if let Some(f) = best.first() {
        draw(&world, &spots, f);
    }
}

/// From above, the road upwards, 10 m a dot: lines every 10 m of height.
fn draw(world: &World, spots: &[Spot], fit: &Fit) {
    const DOT: f32 = 10.0;
    let (w, h) = ((2.0 * WIDE / DOT) as i32, (world.long / DOT) as i32);
    let back = Vec2::from_angle(-fit.turn);
    println!("P3 {w} {h} 255");
    for row in 0..h {
        for column in 0..w {
            let p = vec2(column as f32 * DOT - WIDE, (row - h) as f32 * DOT);
            let (y, wet) = world.at(p).unwrap_or_default();
            let (east, _) = world.at(p + vec2(GRID, 0.0)).unwrap_or((y, false));
            let light = (0.75 + (east - y) * -0.03).clamp(0.3, 1.0);
            let line = if (y / 10.0).floor() != (east / 10.0).floor() {
                0.85
            } else {
                1.0
            };
            let q = back.rotate(p - fit.middle);
            let out = spots
                .iter()
                .filter(|s| s.at.distance_squared(q) < GRID * GRID)
                .map(|s| s.out)
                .fold(f32::MAX, f32::min);
            let rgb = match () {
                () if world.from_road(p) < 14.0 => [20.0; 3],
                () if out < 14.0 => [200.0, 30.0, 30.0],
                () if wet => [60.0, 110.0, 200.0],
                () if out < OWN => [230.0, 200.0, 120.0].map(|c| c * light),
                () => [150.0, 180.0, 110.0].map(|c| c * light * line),
            };
            println!("{} {} {}", rgb[0] as u8, rgb[1] as u8, rgb[2] as u8);
        }
    }
}
