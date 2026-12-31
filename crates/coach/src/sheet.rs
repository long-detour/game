//! Sheet metal, cut out of a surface.

use glam::Vec3;
use std::collections::HashMap;

/// One piece of sheet metal, as triangles.
#[derive(Clone, Debug, Default)]
pub struct Sheet {
    pub positions: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub indices: Vec<u32>,
}

/// How the edge of a sheet is folded over.
#[derive(Clone, Copy, Debug)]
pub struct Fold {
    /// The radius of the bend. The sheet ends this much further out than it's cut.
    pub radius: f32,
    /// How far the edge reaches in, metres.
    pub deep: f32,
    /// Steps round the bend.
    pub steps: usize,
}

/// A corner of a triangle on its way to being cut: where on the grid, and how far from the edge.
#[derive(Clone, Copy)]
struct Corner {
    grid: [f32; 2],
    off: f32,
    /// The grid points it lies between; the same twice for one of them.
    between: [usize; 2],
}

/// What [`cut`] is making.
struct Cutter<S, D> {
    surface: S,
    off: D,
    /// 1 or -1: which side of the grid is out.
    out: f32,
    sheet: Sheet,
    known: HashMap<[usize; 2], u32>,
    /// Edges that were cut, and where on the grid their ends are.
    rim: Vec<[(u32, [f32; 2]); 2]>,
}

/// Cuts a sheet out of a surface. `surface` says where a place on the grid of `rows` by `cols` is;
/// it's asked between the points as well. `off` says how far a place is from the edge of the sheet,
/// in metres, and is less than 0 on it.
pub fn cut(
    [rows, cols]: [usize; 2],
    inside: Vec3,
    fold: Option<Fold>,
    surface: impl Fn(f32, f32) -> Vec3,
    off: impl Fn(Vec3) -> f32,
) -> Sheet {
    let offs: Vec<f32> = (0..rows * cols)
        .map(|i| off(surface((i / cols) as f32, (i % cols) as f32)))
        .collect();
    let mut cutter = Cutter {
        surface,
        off,
        out: 1.0,
        sheet: Sheet::default(),
        known: HashMap::new(),
        rim: vec![],
    };
    // The same side is out all over: the one that mostly looks away from `inside`.
    let looks: f32 = (0..rows * cols)
        .map(|i| {
            let at = [(i / cols) as f32, (i % cols) as f32];
            cutter.ways(at)[2].dot(cutter.at(at) - inside)
        })
        .sum();
    cutter.out = looks.signum();
    let corner = |i: usize| Corner {
        grid: [(i / cols) as f32, (i % cols) as f32],
        off: offs[i],
        between: [i, i],
    };
    for row in 0..rows - 1 {
        for col in 0..cols - 1 {
            let i = row * cols + col;
            for triangle in [[i, i + 1, i + cols], [i + 1, i + cols + 1, i + cols]] {
                cutter.triangle(triangle.map(corner));
            }
        }
    }
    if let Some(fold) = fold {
        cutter.fold(fold);
    }
    cutter.sheet
}

impl<S: Fn(f32, f32) -> Vec3, D: Fn(Vec3) -> f32> Cutter<S, D> {
    fn at(&self, [r, c]: [f32; 2]) -> Vec3 {
        (self.surface)(r, c)
    }

    /// Two ways along the surface, for a step on the grid, and the way out of it.
    fn ways(&self, [r, c]: [f32; 2]) -> [Vec3; 3] {
        const STEP: f32 = 0.02;
        let one = self.at([r + STEP, c]) - self.at([r - STEP, c]);
        let two = self.at([r, c + STEP]) - self.at([r, c - STEP]);
        let normal = one.cross(two).normalize_or(Vec3::Y * self.out);
        [one, two, normal * self.out]
    }

    fn corner(&mut self, corner: Corner) -> u32 {
        let next = self.sheet.positions.len() as u32;
        let known = *self.known.entry(corner.between).or_insert(next);
        if known == next {
            self.sheet.positions.push(self.at(corner.grid));
            self.sheet.normals.push(self.ways(corner.grid)[2]);
        }
        known
    }

    /// Where the edge crosses the side from `a`, which is on the sheet, to `b`, which isn't.
    fn cross(&self, a: Corner, b: Corner) -> Corner {
        let way = |t: f32| std::array::from_fn(|i| a.grid[i] + (b.grid[i] - a.grid[i]) * t);
        let (mut near, mut far) = (0.0, 1.0);
        for _ in 0..16 {
            let half = (near + far) / 2.0;
            if (self.off)(self.at(way(half))) < 0.0 {
                near = half;
            } else {
                far = half;
            }
        }
        let [a, b] = [a.between[0], b.between[0]];
        Corner {
            grid: way(near),
            off: 0.0,
            between: [a.min(b), a.max(b)],
        }
    }

    fn triangle(&mut self, corners: [Corner; 3]) {
        let mut kept = Vec::with_capacity(4);
        for i in 0..3 {
            let (a, b) = (corners[i], corners[(i + 1) % 3]);
            if a.off < 0.0 {
                kept.push(a);
            }
            if (a.off < 0.0) != (b.off < 0.0) {
                kept.push(if a.off < 0.0 {
                    self.cross(a, b)
                } else {
                    self.cross(b, a)
                });
            }
        }
        if kept.len() < 3 {
            return;
        }
        let at: Vec<u32> = kept.iter().map(|&c| self.corner(c)).collect();
        for i in 1..at.len() - 1 {
            self.face([at[0], at[i], at[i + 1]]);
        }
        let cut: Vec<usize> = (0..kept.len())
            .filter(|&i| kept[i].between[0] != kept[i].between[1])
            .collect();
        if let [a, b] = cut[..] {
            self.rim
                .push([(at[a], kept[a].grid), (at[b], kept[b].grid)]);
        }
    }

    /// A triangle, turned so that it faces the way its corners do.
    fn face(&mut self, [a, b, c]: [u32; 3]) {
        let [p, q, r] = [a, b, c].map(|i| self.sheet.positions[i as usize]);
        let normal = (q - p).cross(r - p);
        if normal.length_squared() < 1e-16 {
            return;
        }
        let faces: Vec3 = [a, b, c]
            .map(|i| self.sheet.normals[i as usize])
            .iter()
            .sum();
        let turned = if normal.dot(faces) > 0.0 {
            [a, b, c]
        } else {
            [a, c, b]
        };
        self.sheet.indices.extend(turned);
    }

    /// The way from the sheet over its edge, along the surface.
    fn over(&self, grid: [f32; 2]) -> Vec3 {
        let [one, two, normal] = self.ways(grid);
        let at = self.at(grid);
        const STEP: f32 = 1e-3;
        // How the distance grows along two ways at right angles.
        let side = one.reject_from(normal).normalize_or(Vec3::X);
        let other = normal.cross(side);
        let grows = |way: Vec3| (self.off)(at + way * STEP) - (self.off)(at - way * STEP);
        let out = (side * grows(side) + other * grows(other)).normalize_or(Vec3::ZERO);
        if out == Vec3::ZERO {
            two.normalize_or(Vec3::X)
        } else {
            out
        }
    }

    fn fold(&mut self, fold: Fold) {
        let mut done: HashMap<u32, u32> = HashMap::new();
        for ends in std::mem::take(&mut self.rim) {
            let [a, b] = ends.map(|(edge, grid)| {
                if let Some(&first) = done.get(&edge) {
                    return first;
                }
                let first = self.lip(edge, grid, fold);
                done.insert(edge, first);
                first
            });
            for i in 0..=fold.steps as u32 {
                self.face([a + i, b + i, a + i + 1]);
                self.face([b + i, b + i + 1, a + i + 1]);
            }
        }
    }

    /// The corners from one point of the edge round the bend and in.
    fn lip(&mut self, edge: u32, grid: [f32; 2], fold: Fold) -> u32 {
        let first = self.sheet.positions.len() as u32;
        let (at, out) = (self.sheet.positions[edge as usize], self.over(grid));
        let up = self.sheet.normals[edge as usize];
        for i in 0..=fold.steps {
            let turn = std::f32::consts::FRAC_PI_2 * i as f32 / fold.steps as f32;
            let (sin, cos) = turn.sin_cos();
            self.sheet
                .positions
                .push(at + out * fold.radius * sin - up * fold.radius * (1.0 - cos));
            self.sheet.normals.push(up * cos + out * sin);
        }
        let last = at + out * fold.radius - up * fold.deep.max(fold.radius);
        self.sheet.positions.push(last);
        self.sheet.normals.push(out);
        first
    }
}

impl Sheet {
    /// Its other side, `thick` further in.
    pub fn inner(&self, thick: f32) -> Sheet {
        let mut indices = self.indices.clone();
        for triangle in indices.as_chunks_mut::<3>().0 {
            triangle.swap(1, 2);
        }
        Sheet {
            positions: self
                .positions
                .iter()
                .zip(&self.normals)
                .map(|(p, n)| p - n * thick)
                .collect(),
            normals: self.normals.iter().map(|n| -*n).collect(),
            indices,
        }
    }

    /// The same on the other side of the car.
    pub fn mirrored(mut self) -> Sheet {
        for v in self.positions.iter_mut().chain(&mut self.normals) {
            v.x = -v.x;
        }
        for triangle in self.indices.as_chunks_mut::<3>().0 {
            triangle.swap(1, 2);
        }
        self
    }

    /// Square metres.
    pub fn area(&self) -> f32 {
        self.indices
            .as_chunks::<3>()
            .0
            .iter()
            .map(|t| {
                let [a, b, c] = t.map(|i| self.positions[i as usize]);
                (b - a).cross(c - a).length() / 2.0
            })
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Outline;
    use glam::Vec2;
    use std::f32::consts::PI;

    const SIZE: [usize; 2] = [21, 31];

    /// A bent sheet, 1 m high and 1.5 m long.
    fn flank(r: f32, c: f32) -> Vec3 {
        let y = r / 20.0;
        Vec3::new(0.8 + 0.1 * (y * PI).sin(), y, c / 20.0 - 0.75)
    }

    fn door() -> Outline {
        let [low, high] = [Vec2::new(-0.43, 0.21), Vec2::new(0.37, 0.83)];
        let corners = [
            low,
            Vec2::new(high.x, low.y),
            high,
            Vec2::new(low.x, high.y),
        ];
        Outline::new(&corners, 0.05)
    }

    fn side(p: Vec3) -> Vec2 {
        Vec2::new(p.z, p.y)
    }

    #[test]
    fn a_door_and_its_hole_fill_the_flank_but_for_the_gap() {
        let door = door();
        let whole = cut(SIZE, Vec3::ZERO, None, flank, |_| -1.0).area();
        let part = cut(SIZE, Vec3::ZERO, None, flank, |p| door.distance(side(p))).area();
        let gap = 0.006;
        let hole = |p| gap - door.distance(side(p));
        let rest = cut(SIZE, Vec3::ZERO, None, flank, hole).area();
        let round = 2.0 * (0.80 + 0.62);
        let left = whole - part - rest;
        assert!((left / gap / round - 1.0).abs() < 0.08, "{left} m2 of gap");
    }

    #[test]
    fn everything_faces_out_and_the_edge_goes_in() {
        let door = door();
        let fold = Fold {
            radius: 0.003,
            deep: 0.02,
            steps: 3,
        };
        let sheet = cut(SIZE, Vec3::ZERO, Some(fold), flank, |p| {
            door.distance(side(p))
        });
        for t in sheet.indices.as_chunks::<3>().0 {
            let [a, b, c] = t.map(|i| sheet.positions[i as usize]);
            let normal = (b - a).cross(c - a).normalize_or(Vec3::ZERO);
            let faces = sheet.normals[t[0] as usize];
            assert!(
                normal == Vec3::ZERO || normal.dot(faces) > 0.0,
                "{normal} {faces}"
            );
        }
        for p in &sheet.positions {
            assert!(
                door.distance(side(*p)) < fold.radius + 1e-3,
                "{p} sticks out"
            );
        }
        let deepest = |p: &Vec3| flank(p.y * 20.0, 0.0).x - p.x;
        let deep = sheet.positions.iter().map(deepest).fold(0.0, f32::max);
        assert!((deep - 0.02).abs() < 0.005, "{deep} m deep");
    }
}
