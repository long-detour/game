//! What the dog is made of: 19 joints, and fur over them. It faces -Z, and its paws are at 0.

use super::head;
use crate::car_body::{Shape, hex};
use bevy::{mesh::VertexAttributeValues, prelude::*};

pub const JOINTS: usize = 19;

pub const HIPS: usize = 0;
pub const CHEST: usize = 1;
pub const NECK: usize = 2;
pub const HEAD: usize = 3;
pub const JAW: usize = 4;
/// Left, right.
pub const EAR: [usize; 2] = [5, 6];
/// Its root, and halfway along.
pub const TAIL: [usize; 2] = [7, 8];
/// From the shoulders, and from the elbows.
pub const ARM: [usize; 2] = [9, 11];
pub const FOREARM: [usize; 2] = [10, 12];
/// Behind: from the hip, from the knee, and from the heel, which a dog has halfway up.
pub const THIGH: [usize; 2] = [13, 16];
pub const SHANK: [usize; 2] = [14, 17];
pub const PAW: [usize; 2] = [15, 18];

/// Which joint each hangs on, and where it is when it stands.
pub const REST: [(usize, Vec3); JOINTS] = [
    (HIPS, Vec3::new(0.0, 0.50, 0.24)),
    (HIPS, Vec3::new(0.0, 0.51, 0.04)),
    (CHEST, Vec3::new(0.0, 0.54, -0.25)),
    (NECK, Vec3::new(0.0, 0.70, -0.36)),
    (HEAD, Vec3::new(0.0, 0.705, -0.41)),
    (HEAD, Vec3::new(-0.046, 0.795, -0.355)),
    (HEAD, Vec3::new(0.046, 0.795, -0.355)),
    (HIPS, Vec3::new(0.0, 0.545, 0.33)),
    (TAIL[0], Vec3::new(0.0, 0.50, 0.48)),
    (CHEST, Vec3::new(-0.080, 0.44, -0.22)),
    (ARM[0], Vec3::new(-0.080, 0.26, -0.20)),
    (CHEST, Vec3::new(0.080, 0.44, -0.22)),
    (ARM[1], Vec3::new(0.080, 0.26, -0.20)),
    (HIPS, Vec3::new(-0.080, 0.46, 0.25)),
    (THIGH[0], Vec3::new(-0.082, 0.29, 0.19)),
    (SHANK[0], Vec3::new(-0.082, 0.14, 0.33)),
    (HIPS, Vec3::new(0.080, 0.46, 0.25)),
    (THIGH[1], Vec3::new(0.082, 0.29, 0.19)),
    (SHANK[1], Vec3::new(0.082, 0.14, 0.33)),
];

pub(super) const FUR: u32 = 0x94602f;
pub(super) const SADDLE: u32 = 0x3b2a1e;
pub(super) const CREAM: u32 = 0xe3d3b8;
pub(super) const BLACK: u32 = 0x120f0e;

#[derive(Default)]
pub(super) struct Body {
    pub(super) shape: Shape,
    joints: Vec<[u16; 4]>,
    weights: Vec<[f32; 4]>,
}

impl Body {
    /// Fur along a path: at each place, half as wide and half as high. Both ends are closed.
    pub(super) fn along(&mut self, rings: &[[f32; 5]], sides: usize) {
        let place = |r: &[f32; 5]| Vec3::new(r[0], r[1], r[2]);
        let (first, last) = (rings[0], rings[rings.len() - 1]);
        let ends = |a: Vec3, b: Vec3| a + (a - b).normalize() * 0.004;
        let mut path = vec![ends(place(&first), place(&rings[1]))];
        path.extend(rings.iter().map(place));
        path.push(ends(place(&last), place(&rings[rings.len() - 2])));
        self.shape.bar(&path, sides, |i| {
            if i == 0 || i > rings.len() {
                Vec2::splat(0.0005)
            } else {
                Vec2::new(rings[i - 1][3], rings[i - 1][4])
            }
        });
    }

    /// Something small and round.
    pub(super) fn blob(&mut self, middle: Vec3, size: Vec3) {
        self.shape.grid(6, 10, middle, |r, c| {
            let (flat, y) = (std::f32::consts::PI * r as f32 / 5.0).sin_cos();
            let (sin, cos) = (std::f32::consts::TAU * (c % 9) as f32 / 9.0).sin_cos();
            middle + Vec3::new(flat * cos, y, flat * sin) * size
        });
    }

    /// All that was added since the last time gets its colour by where it is.
    pub(super) fn paint(&mut self, colour: impl Fn(Vec3) -> LinearRgba) {
        let from = self.joints.len();
        let new = self.shape.positions[from..].iter();
        for (c, p) in self.shape.colours[from..].iter_mut().zip(new) {
            *c = colour(Vec3::from(*p)).to_f32_array();
        }
    }

    /// All that was added since the last time hangs on these: two joints, and how much the second.
    pub(super) fn hang(&mut self, on: impl Fn(Vec3) -> (usize, usize, f32)) {
        for p in &self.shape.positions[self.joints.len()..] {
            let (a, b, share) = on(Vec3::from(*p));
            let share = share.clamp(0.0, 1.0);
            let share = share * share * (3.0 - 2.0 * share);
            self.joints.push([a as u16, b as u16, 0, 0]);
            self.weights.push([1.0 - share, share, 0.0, 0.0]);
        }
    }
}

/// 0 below `from`, 1 above `to`, and softly between.
pub(super) fn ramp(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Fur is never of one colour: lighter and darker in tufts.
pub(super) fn tufts(p: Vec3) -> f32 {
    1.0 + 0.10 * (p.x * 91.0 + p.z * 47.0).sin() * (p.y * 83.0 - p.z * 61.0).sin()
}

fn coat(p: Vec3) -> LinearRgba {
    let (fur, saddle, cream) = (hex(FUR), hex(SADDLE), hex(CREAM));
    let back = ramp(0.50, 0.57, p.y) * ramp(-0.30, -0.14, p.z);
    let belly = ramp(0.44, 0.38, p.y) + ramp(-0.27, -0.33, p.z) * ramp(0.62, 0.55, p.y);
    fur.mix(&saddle, back).mix(&cream, belly.min(1.0)) * tufts(p)
}

pub fn mesh() -> Mesh {
    let mut b = Body::default();
    trunk(&mut b);
    head::add(&mut b);
    for i in 0..2 {
        front(&mut b, i);
        rear(&mut b, i);
    }
    b.shape
        .mesh()
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_JOINT_INDEX,
            VertexAttributeValues::Uint16x4(b.joints),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, b.weights)
}

fn trunk(b: &mut Body) {
    b.along(
        &[
            [0.0, 0.500, -0.340, 0.040, 0.050],
            [0.0, 0.498, -0.325, 0.066, 0.088],
            [0.0, 0.488, -0.280, 0.094, 0.126],
            [0.0, 0.476, -0.190, 0.108, 0.146],
            [0.0, 0.482, -0.080, 0.107, 0.134],
            [0.0, 0.498, 0.030, 0.096, 0.112],
            [0.0, 0.508, 0.130, 0.088, 0.096],
            [0.0, 0.508, 0.220, 0.090, 0.100],
            [0.0, 0.502, 0.290, 0.082, 0.092],
            [0.0, 0.500, 0.335, 0.056, 0.062],
            [0.0, 0.505, 0.352, 0.028, 0.030],
        ],
        18,
    );
    b.paint(coat);
    b.hang(|p| (CHEST, HIPS, (p.z + 0.08) / 0.24));
    neck(b);
    collar(b);
    tail(b);
}

fn neck(b: &mut Body) {
    // The neck, with a thick ruff.
    b.along(
        &[
            [0.0, 0.490, -0.215, 0.080, 0.090],
            [0.0, 0.540, -0.255, 0.086, 0.104],
            [0.0, 0.605, -0.300, 0.076, 0.092],
            [0.0, 0.670, -0.335, 0.064, 0.074],
            [0.0, 0.730, -0.362, 0.052, 0.056],
        ],
        16,
    );
    b.paint(|p| {
        // Cream in front, down to the chest.
        let front = ramp(0.02, 0.07, (0.80 - p.y) * 0.55 - p.z - 0.375);
        hex(FUR).mix(&hex(CREAM), front) * tufts(p)
    });
    b.hang(|p| {
        if p.y < 0.60 {
            (CHEST, NECK, (p.y - 0.50) / 0.10)
        } else {
            (NECK, HEAD, (p.y - 0.65) / 0.10)
        }
    });
}

fn tail(b: &mut Body) {
    b.along(
        &[
            [0.0, 0.535, 0.315, 0.026, 0.028],
            [0.0, 0.540, 0.350, 0.030, 0.032],
            [0.0, 0.525, 0.420, 0.036, 0.040],
            [0.0, 0.500, 0.490, 0.041, 0.046],
            [0.0, 0.475, 0.560, 0.038, 0.042],
            [0.0, 0.455, 0.620, 0.024, 0.027],
            [0.0, 0.445, 0.655, 0.007, 0.008],
        ],
        12,
    );
    b.paint(|p| {
        let tip = ramp(0.55, 0.61, p.z);
        hex(SADDLE).mix(&hex(CREAM), tip) * tufts(p)
    });
    b.hang(|p| {
        if p.z < 0.38 {
            (HIPS, TAIL[0], (p.z - 0.31) / 0.05)
        } else {
            (TAIL[0], TAIL[1], (p.z - 0.41) / 0.14)
        }
    });
}

fn collar(b: &mut Body) {
    let (middle, up) = (Vec3::new(0.0, 0.655, -0.327), Vec3::new(0.0, 0.87, -0.49));
    let across = up.cross(Vec3::X).normalize();
    b.shape.colour = hex(0x9c2f22);
    b.shape.grid(4, 21, middle, |r, c| {
        let (sin, cos) = (std::f32::consts::TAU * (c % 20) as f32 / 20.0).sin_cos();
        let (high, out) = [(-0.012, 0.0), (-0.010, 0.006), (0.010, 0.006), (0.012, 0.0)][r];
        let ring = Vec3::X * cos * (0.068 + out) + across * sin * (0.079 + out);
        middle + ring + up.normalize() * high
    });
    b.shape.colour = hex(0xc9a24a);
    b.blob(
        Vec3::new(0.0, 0.600, -0.404),
        Vec3::new(0.014, 0.016, 0.005),
    );
    b.hang(|_| (NECK, NECK, 0.0));
}

fn socks(p: Vec3) -> LinearRgba {
    let (fur, cream) = (hex(FUR), hex(CREAM));
    fur.mix(&cream, ramp(0.15, 0.11, p.y)) * tufts(p)
}

/// The front of a paw, with its toes.
fn paw(b: &mut Body, x: f32, z: f32) {
    b.blob(
        Vec3::new(x, 0.022, z - 0.018),
        Vec3::new(0.029, 0.022, 0.040),
    );
    for toe in [-0.016, 0.0, 0.016f32] {
        let at = Vec3::new(x + toe, 0.016, z - 0.050 + toe.abs() * 0.5);
        b.blob(at, Vec3::new(0.0105, 0.015, 0.017));
    }
}

fn front(b: &mut Body, i: usize) {
    let x = [-1.0, 1.0][i] * 0.080;
    b.along(
        &[
            [x * 0.85, 0.520, -0.200, 0.030, 0.050],
            [x * 0.95, 0.470, -0.212, 0.044, 0.070],
            [x, 0.400, -0.212, 0.042, 0.062],
            [x, 0.320, -0.200, 0.034, 0.045],
            [x, 0.260, -0.196, 0.028, 0.034],
            [x, 0.180, -0.202, 0.023, 0.026],
            [x, 0.100, -0.206, 0.021, 0.023],
            [x, 0.055, -0.210, 0.023, 0.024],
            [x, 0.020, -0.214, 0.024, 0.026],
        ],
        12,
    );
    paw(b, x, -0.215);
    b.paint(socks);
    b.hang(|p| {
        if p.y > 0.36 {
            (ARM[i], CHEST, (p.y - 0.43) / 0.10)
        } else {
            (FOREARM[i], ARM[i], (p.y - 0.22) / 0.08)
        }
    });
}

fn rear(b: &mut Body, i: usize) {
    let x = [-1.0, 1.0][i] * 0.082;
    b.along(
        &[
            [x * 0.75, 0.540, 0.255, 0.030, 0.055],
            [x * 0.90, 0.480, 0.250, 0.048, 0.090],
            [x, 0.400, 0.232, 0.048, 0.084],
            [x, 0.330, 0.212, 0.039, 0.062],
            [x, 0.280, 0.215, 0.031, 0.046],
            [x, 0.220, 0.260, 0.025, 0.034],
            [x, 0.170, 0.305, 0.021, 0.027],
            [x, 0.135, 0.328, 0.021, 0.026],
            [x, 0.090, 0.326, 0.020, 0.022],
            [x, 0.050, 0.320, 0.022, 0.023],
            [x, 0.020, 0.314, 0.024, 0.026],
        ],
        12,
    );
    paw(b, x, 0.312);
    b.paint(socks);
    b.hang(|p| {
        if p.y > 0.36 {
            (THIGH[i], HIPS, (p.y - 0.46) / 0.09)
        } else if p.y > 0.20 {
            (SHANK[i], THIGH[i], (p.y - 0.25) / 0.08)
        } else {
            (PAW[i], SHANK[i], (p.y - 0.115) / 0.05)
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_isnt_dear() {
        let dog = mesh();
        let triangles = dog.indices().unwrap().len() / 3;
        println!("{triangles} triangles");
        assert!(triangles < 6000 && dog.count_vertices() < 5000);
    }
}
