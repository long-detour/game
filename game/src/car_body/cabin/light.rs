//! How much daylight gets where in the cabin. It only comes in at the windows.

use crate::car_body::shape::Shape;
use bevy::prelude::*;

/// The windows, as small pieces: where each is, and how large, as the way it faces.
pub struct Light(Vec<(Vec3, Vec3)>);

/// What gets everywhere, from one thing to the next.
const LEAST: f32 = 0.09;
/// Leather and cloth pass light on, too.
const PASSED_ON: f32 = 1.5;

impl Light {
    pub fn through(windows: &[([f32; 2], [f32; 2])]) -> Self {
        let mut pieces = Vec::new();
        const ACROSS: usize = 4;
        for (p, t) in windows {
            for i in 0..ACROSS {
                let way = |[a, b]: [f32; 2], k: f32| a + (b - a) * k;
                let step = 1.0 / ACROSS as f32;
                let at = |k: f32, up: f32| crate::car_body::skin::cabin(way(*p, k), way(*t, up));
                let k = i as f32 * step;
                let (a, b) = (at(k, 0.5), at(k + step, 0.5));
                let (low, high) = (at(k + step / 2.0, 0.0), at(k + step / 2.0, 1.0));
                let middle = at(k + step / 2.0, 0.5);
                let size = (b - a).cross(high - low);
                let out = size.dot(middle - Vec3::new(0.0, 0.9, 0.38)).signum();
                pieces.push((middle, size * out));
            }
        }
        Self(pieces)
    }

    /// 0 to 1, for a surface that faces along `normal`.
    fn at(&self, p: Vec3, normal: Vec3) -> f32 {
        let sky: f32 = self
            .0
            .iter()
            .map(|(window, size)| {
                let to = window - p;
                let far = to.length_squared() + 0.01;
                let falls = to.dot(normal).max(0.0) * to.dot(*size).max(0.0);
                falls / (far * far * std::f32::consts::PI)
            })
            .sum();
        (LEAST + PASSED_ON * sky).min(1.0)
    }

    /// Darkens all corners since `first`.
    pub fn falls_on(&self, shape: &mut Shape, first: usize) {
        for i in first..shape.positions.len() {
            let (at, normal) = (shape.positions[i].into(), shape.normals[i].into());
            // Above 2 it also says what stuff it is: see `made_of` in ../shape.rs.
            let alpha = &mut shape.colours[i][3];
            let stuff = ((*alpha - 1e-3) / 2.0).floor() * 2.0;
            *alpha = stuff + (*alpha - stuff) * self.at(at, normal);
        }
    }
}
