//! The land round the lap.

use glam::Vec2;

/// A square grid of heights, with no corners between its points.
pub struct Land {
    /// Of the first point: x, and north of 0, which is -z.
    from: Vec2,
    step: f32,
    columns: usize,
    heights: Vec<f32>,
}

impl Land {
    /// Heights count from the one at `zero`.
    pub fn read(file: &str, zero: Vec2) -> Self {
        let mut lines = file.lines().filter(|line| !line.starts_with('#'));
        let numbers = |line: &str| -> Vec<f32> {
            let all = line.split_whitespace();
            all.map(|n| n.parse().expect("a number")).collect()
        };
        let head = numbers(lines.next().expect("the grid's measures"));
        let mut land = Self {
            from: Vec2::new(head[0], head[1]),
            step: head[2],
            columns: head[3] as usize,
            heights: lines.flat_map(numbers).collect(),
        };
        let start = land.height(zero.x, zero.y);
        land.heights.iter_mut().for_each(|y| *y -= start);
        land
    }

    pub fn height(&self, x: f32, z: f32) -> f32 {
        let (columns, rows) = (self.columns, self.heights.len() / self.columns);
        let u = (x - self.from.x) / self.step;
        let v = (-z - self.from.y) / self.step;
        // Beyond the edge it stays as high as there.
        let u = u.clamp(0.0, (columns - 1) as f32);
        let v = v.clamp(0.0, (rows - 1) as f32);
        let (i, j) = (u as usize, v as usize);
        let (a, b) = (weights(u - i as f32), weights(v - j as f32));
        let mut sum = 0.0;
        for (row, b) in b.into_iter().enumerate() {
            let y = (j + row).saturating_sub(1).min(rows - 1) * columns;
            for (column, a) in a.into_iter().enumerate() {
                sum += self.heights[y + (i + column).saturating_sub(1).min(columns - 1)] * a * b;
            }
        }
        sum
    }
}

/// Of the point before, the two round the place, and the one after. Softer than the points (a B-spline).
fn weights(t: f32) -> [f32; 4] {
    let (t2, t3) = (t * t, t * t * t);
    [
        (1.0 - t).powi(3) / 6.0,
        (3.0 * t3 - 6.0 * t2 + 4.0) / 6.0,
        (3.0 * (t + t2 - t3) + 1.0) / 6.0,
        t3 / 6.0,
    ]
}
