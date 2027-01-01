//! Which part of the lap is nearest, for any place: looked up, as a wheel asks a thousand times a second.

use glam::Vec2;

const CELL: f32 = 8.0;
/// The grid goes this far past the lap. Further out, the edge's answer will do.
const PAST: f32 = 120.0;

pub struct Near {
    from: Vec2,
    columns: usize,
    rows: usize,
    /// For the middle of each cell, the nearest point of the lap.
    cells: Vec<u16>,
}

impl Near {
    pub fn new(lap: &[Vec2]) -> Self {
        let (low, high) = lap.iter().fold((lap[0], lap[0]), |(low, high), p| {
            (low.min(*p), high.max(*p))
        });
        let from = low - PAST;
        let size = ((high + PAST - from) / CELL).ceil();
        let (columns, rows) = (size.x as usize, size.y as usize);
        let mut cells = Vec::with_capacity(columns * rows);
        for row in 0..rows {
            for column in 0..columns {
                let middle = from + (Vec2::new(column as f32, row as f32) + 0.5) * CELL;
                let far = |i: &usize| lap[*i].distance_squared(middle);
                // Every sixth first, then those round the best.
                let rough = (0..lap.len())
                    .step_by(6)
                    .min_by(|a, b| far(a).total_cmp(&far(b)))
                    .unwrap_or(0);
                let best = (rough.saturating_sub(5)..(rough + 6).min(lap.len()))
                    .min_by(|a, b| far(a).total_cmp(&far(b)))
                    .unwrap_or(rough);
                cells.push(best as u16);
            }
        }
        Self {
            from,
            columns,
            rows,
            cells,
        }
    }

    /// A point of the lap near `place`: the best of those its cell and the three beside it know.
    pub fn guess(&self, place: Vec2, far: impl Fn(usize) -> f32) -> usize {
        let at = (place - self.from) / CELL - 0.5;
        let column = |c: f32| (c.max(0.0) as usize).min(self.columns - 1);
        let row = |r: f32| (r.max(0.0) as usize).min(self.rows - 1);
        let mut best = (f32::MAX, 0);
        for (c, r) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
            let cell = row(at.y + r) * self.columns + column(at.x + c);
            let point = self.cells[cell] as usize;
            let d = far(point);
            if d < best.0 {
                best = (d, point);
            }
        }
        best.1
    }
}
