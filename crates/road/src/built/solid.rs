//! What a car can't go through.

use super::Built;
use crate::{
    cafe,
    mile::{Along, Kind, Prop, Solid},
};
use glam::{Quat, Vec2, Vec3};

/// The solid things are kept in squares of this size.
const CELL: f32 = 24.0;

impl Built {
    /// Writes down what a car can't go through.
    pub(super) fn make_solid(&mut self) {
        for line in self.rail_lines() {
            for ends in line.windows(2) {
                self.add_solid(Solid {
                    a: ends[0],
                    b: ends[1],
                    radius: 0.12,
                    wall: false,
                });
            }
        }
        for row in self.rows() {
            let (radius, alone) = match row.along {
                Along::Poles => (0.17, true),
                Along::Fence => (0.10, false),
                Along::Wall => (0.28, false),
                Along::Table => (0.8, true),
                Along::Barn => (5.6, true),
                Along::Barrel => (0.32, true),
                Along::Gate => (0.13, true),
                Along::Letterbox => (0.08, true),
                // A car rolls over it.
                Along::Tyre => continue,
            };
            if let Some(end) = row.leaf() {
                self.add_solid(Solid {
                    a: row.points[0],
                    b: end,
                    radius: 0.06,
                    wall: false,
                });
            }
            for (i, &a) in row.points.iter().enumerate() {
                let next = if alone { None } else { row.points.get(i + 1) };
                self.add_solid(Solid {
                    a,
                    b: next.copied().unwrap_or(a),
                    radius,
                    wall: false,
                });
            }
        }
        self.make_props_solid(0);
    }

    /// For a land that was changed after the mile was built: how much higher each thing stands, or
    /// `None` if there's no room for it any more.
    pub fn stand_again(&mut self, higher: &[Option<f32>]) {
        let mut all = higher.iter();
        self.props.retain_mut(|prop| {
            let higher = all.next().copied().flatten();
            prop.pos.y += higher.unwrap_or(0.0);
            higher.is_some()
        });
        self.solids.clear();
        self.make_solid();
    }

    /// More things, as solid as the others.
    pub fn stand_too(&mut self, more: Vec<Prop>) {
        let first = self.props.len();
        self.props.extend(more);
        self.make_props_solid(first);
    }

    /// From the `first` on.
    fn make_props_solid(&mut self, first: usize) {
        for i in first..self.props.len() {
            let Prop {
                kind,
                pos,
                yaw,
                scale,
                ..
            } = self.props[i];
            if kind == Kind::Cafe {
                self.add_walls(pos, yaw);
            }
            if let Some(radius) = kind.radius() {
                self.add_solid(Solid {
                    a: pos,
                    b: pos,
                    radius: radius * scale,
                    wall: false,
                });
            }
        }
    }

    /// In pieces: a thing is found by where its middle is.
    fn add_walls(&mut self, pos: Vec3, yaw: f32) {
        const LONG: f32 = 2.0;
        let turn = Quat::from_rotation_y(yaw);
        for [from, to] in cafe::walls() {
            let pieces = (from.distance(to) / LONG).ceil();
            let at = |i: f32| {
                let p = from.lerp(to, i / pieces);
                pos + turn * Vec3::new(p.x, 0.0, p.y)
            };
            for i in 0..pieces as i32 {
                self.add_solid(Solid {
                    a: at(i as f32),
                    b: at(i as f32 + 1.0),
                    radius: 0.12,
                    wall: true,
                });
            }
        }
    }

    pub(crate) fn add_solid(&mut self, solid: Solid) {
        let middle = (solid.a + solid.b) / 2.0;
        let cell = |v: f32| (v / CELL).floor() as i32;
        let key = (cell(middle.x), cell(middle.z));
        self.solids.entry(key).or_default().push(solid);
    }

    pub fn solids_near(&self, at: Vec2, reach: f32, mut each: impl FnMut(Solid)) {
        // The thickest thing, with room to spare.
        let far = reach + 2.5;
        let cell = |v: f32| (v / CELL).floor() as i32;
        for cx in cell(at.x - far)..=cell(at.x + far) {
            for cz in cell(at.y - far)..=cell(at.y + far) {
                for &solid in self.solids.get(&(cx, cz)).into_iter().flatten() {
                    if solid.distance(at) < reach {
                        each(solid);
                    }
                }
            }
        }
    }
}
