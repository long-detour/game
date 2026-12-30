//! How long the road's answers take: `cargo run --release -p road --example speed`

use road::{MILE, Road};
use std::{hint::black_box, time::Instant};

fn main() {
    let time = |name: &str, count: u32, mut what: Box<dyn FnMut(u32) + '_>| {
        let start = Instant::now();
        (0..count).for_each(&mut what);
        let each = start.elapsed().as_nanos() as f32 / count as f32;
        println!("{name:32} {each:9.0} ns");
    };
    time(
        "Road::default()",
        5,
        Box::new(|_| {
            black_box(Road::default());
        }),
    );
    let road = Road::default();
    let place = |i: u32, wide: f32| {
        let s = (i as f32 * 7.77) % (2.0 * MILE);
        let across = ((i as f32 * 0.618).fract() - 0.5) * 2.0 * wide;
        let f = road.at(s);
        (s, across, f.pos + f.right * across)
    };
    for wide in [3.0, 25.0, 200.0, 1000.0] {
        let spots: Vec<_> = (0..20_000).map(|i| place(i, wide)).collect();
        println!("within {wide} m of the road:");
        let n = spots.len() as u32;
        time(
            "  at",
            n,
            Box::new(|i| {
                black_box(road.at(spots[i as usize].0));
            }),
        );
        time(
            "  nearest",
            n,
            Box::new(|i| {
                let p = spots[i as usize].2;
                black_box(road.nearest(p.x, p.z));
            }),
        );
        time(
            "  height",
            n,
            Box::new(|i| {
                let p = spots[i as usize].2;
                black_box(road.height(p.x, p.z));
            }),
        );
        time(
            "  ground",
            n,
            Box::new(|i| {
                let p = spots[i as usize].2;
                black_box(road.ground(p.x, p.z));
            }),
        );
    }
}
