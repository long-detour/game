//! Heights, water, lines and places for drawing a map: `dump DIR`
use glam::{Vec2, vec2};
use road::*;
use std::fmt::Write;
fn main() {
    let dir = std::env::args().nth(1).unwrap();
    let road = Road::default();
    let track = Road::track();
    let lap = track.lap().unwrap();
    let (w, h) = (360i32, 622i32); // 10 m: x -2400..1200, z 100..-6120
    let mut raw: Vec<u8> = vec![];
    for j in 0..h {
        for i in 0..w {
            let (x, z) = (i as f32 * 10.0 - 2400.0, 100.0 - j as f32 * 10.0);
            let y = road.height(x, z);
            let wet = road.placed(road.index_of(z)).water().is_some_and(|q| y < q);
            raw.extend(y.to_le_bytes());
            raw.extend((wet as i32 as f32).to_le_bytes());
        }
    }
    std::fs::write(format!("{dir}/grid.bin"), raw).unwrap();
    let mut t = String::new();
    for i in -5..((4.0 * MILE / 10.0) as i32 + 10) {
        let f = road.at(i as f32 * 10.0);
        writeln!(t, "road {} {} {} {}", f.pos.x, f.pos.z, f.pos.y, i * 10).unwrap();
    }
    let pts: Vec<Vec2> = (0..(lap.length() / 20.0) as i32)
        .map(|i| {
            let p = lap.at(i as f32 * 20.0).pos;
            vec2(p.x, p.z)
        })
        .collect();
    let mid = (pts.iter().copied().reduce(Vec2::min).unwrap()
        + pts.iter().copied().reduce(Vec2::max).unwrap())
        * 0.5;
    let c = {
        let f = road.at(2220.0).pos;
        vec2(-1040.0, f.z)
    };
    let way = Vec2::from_angle(195f32.to_radians());
    for (i, s) in (0..(lap.length() / 10.0) as i32).map(|i| (i, i as f32 * 10.0)) {
        let p = lap.at(s).pos;
        let q = c + way.rotate(vec2(p.x, p.z) - mid);
        writeln!(t, "lap {} {} {} {}", q.x, q.y, p.y, i * 10).unwrap();
    }
    for m in 0..4 {
        let p = road.placed(m);
        writeln!(t, "mile {} {} {}", p.origin.x, p.origin.z, p.mile.name).unwrap();
        for prop in p.props() {
            let q = prop.pos + p.origin;
            writeln!(t, "prop {} {} {:?}", q.x, q.z, prop.kind).unwrap();
        }
        for r in p.rows() {
            let q = r.points[0] + p.origin;
            writeln!(t, "row {} {} {:?}", q.x, q.z, r.along).unwrap();
        }
    }
    std::fs::write(format!("{dir}/lines.txt"), t).unwrap();
}
