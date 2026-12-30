//! A picture of a mile from above, and its numbers: `cargo run --example map -- 0 > mile.ppm`

use road::{MILE, Road};

fn main() {
    let index = std::env::args().nth(1).map_or(0, |n| n.parse().unwrap());
    let road = Road::default();
    let start = std::time::Instant::now();
    let placed = road.placed(index);
    for i in 0..=32 {
        let f = road.at(index as f32 * MILE + i as f32 * 50.0);
        let p = f.pos - placed.origin;
        eprintln!(
            "{:5} m  x {:6.1}  y {:5.1}  z {:7.1}  grade {:5.1}%  radius {:6.0}  bank {:4.1}%",
            i * 50,
            p.x,
            p.y,
            p.z,
            f.grade * 100.0,
            1.0 / f.curvature,
            f.bank * 100.0
        );
    }
    let (w, h) = (700, (-placed.end().z / 2.0) as usize);
    print!("P3 {w} {h} 255 ");
    let mut trees = vec![0u8; w * h];
    for p in placed.props() {
        let (x, y) = (
            (p.pos.x / 2.0) as i32 + 350,
            h as i32 + (p.pos.z / 2.0) as i32,
        );
        if (0..w as i32).contains(&x) && (0..h as i32).contains(&y) {
            trees[y as usize * w + x as usize] = 1 + p.kind as u8;
        }
    }
    for row in 0..h {
        for column in 0..w {
            let x = placed.origin.x + (column as f32 - 350.0) * 2.0;
            let z = placed.origin.z - (h - row) as f32 * 2.0 + 1.0;
            let y = road.height(x, z);
            let light = ((road.height(x + 2.0, z) - y) * -0.25 + 0.7).clamp(0.2, 1.0);
            let (_, lateral) = road.nearest(x, z);
            let contour = (y / 5.0).floor() != (road.height(x + 1.0, z) / 5.0).floor();
            let rgb = if lateral.abs() < 4.5 {
                [40.0; 3]
            } else if trees[row * w + column] > 0 {
                [20.0, 90.0, 40.0]
            } else if placed.water().is_some_and(|w| y < w) {
                [70.0, 110.0, 190.0]
            } else {
                let c = if contour { 0.75 } else { 1.0 } * light;
                [190.0 * c, 200.0 * c, 130.0 * c]
            };
            print!("{} {} {} ", rgb[0] as u8, rgb[1] as u8, rgb[2] as u8);
        }
    }
    eprintln!("{} things, {:?}", placed.props().len(), start.elapsed());
}
