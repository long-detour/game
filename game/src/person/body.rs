//! What a person is made of: rings of cloth and skin round the joints of `person.rs`.

use super::{ARM, CHEST, FINGERS, FOOT, FOREARM, HIPS, PACK, Pose, SHIN, THIGH, head};
use crate::car_body::{Shape, hex};
use bevy::{mesh::VertexAttributeValues, prelude::*};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug)]
pub enum Hat {
    None,
    /// A knitted one.
    Beanie(u32),
    /// With a brim all round.
    Brim(u32),
}

/// What somebody looks like; colours as in 0xrrggbb.
#[derive(Clone, Copy, Debug)]
pub struct Clothes {
    pub skin: u32,
    pub hair: u32,
    /// Metres of hair below the ears.
    pub long: f32,
    pub hat: Hat,
    pub jacket: u32,
    pub trousers: u32,
    pub shoes: u32,
    pub pack: u32,
}

#[derive(Default)]
pub(super) struct Body {
    pub(super) shape: Shape,
    joints: Vec<[u16; 4]>,
    weights: Vec<[f32; 4]>,
}

/// One ring: its middle, and half its width (x) and depth (z).
pub(super) type Ring = (Vec3, f32, f32);

pub(super) fn ring(x: f32, y: f32, z: f32, wide: f32, deep: f32) -> Ring {
    (Vec3::new(x, y, z), wide, deep)
}

impl Body {
    /// All that was added since the last time hangs on these: two joints, and how much the second.
    pub(super) fn hang(&mut self, on: impl Fn(Vec3) -> (usize, usize, f32)) {
        for p in &self.shape.positions[self.joints.len()..] {
            let (a, b, share) = on(Vec3::from(*p));
            self.joints.push([a as u16, b as u16, 0, 0]);
            self.weights.push([1.0 - share, share, 0.0, 0.0]);
        }
    }

    /// Skin or cloth over rings, one after the other. A higher `n` is boxier.
    pub(super) fn over(&mut self, rings: &[Ring], n: f32) {
        const ROUND: usize = 18;
        let middle = rings.iter().map(|r| r.0).sum::<Vec3>() / rings.len() as f32;
        // Closed at both ends.
        let last = rings.len() - 1;
        self.shape.grid(rings.len() + 2, ROUND + 1, middle, |r, c| {
            let (at, wide, deep) = rings[r.saturating_sub(1).min(last)];
            if r == 0 || r == last + 2 {
                return at;
            }
            let (sin, cos) = (TAU * (c % ROUND) as f32 / ROUND as f32).sin_cos();
            let boxy = |v: f32| v.signum() * v.abs().powf(2.0 / n);
            at + Vec3::new(boxy(cos) * wide, 0.0, boxy(sin) * deep)
        });
    }

    pub(super) fn colour(&mut self, c: u32) {
        self.shape.colour = hex(c);
    }
}

/// From one joint to the next, softly over `soft` metres above and below `at`.
pub(super) fn blend(
    a: usize,
    b: usize,
    at: f32,
    soft: f32,
) -> impl Fn(Vec3) -> (usize, usize, f32) {
    move |p| {
        let t = ((at + soft - p.y) / (2.0 * soft)).clamp(0.0, 1.0);
        (a, b, t * t * (3.0 - 2.0 * t))
    }
}

fn above(c: &Clothes) -> Body {
    let mut b = Body::default();
    for i in 0..2 {
        arm(&mut b, c, i);
    }
    trunk(&mut b, c);
    head::add(&mut b, c);
    b
}

/// As a part of something, holding still: down to the hips, for whoever sits behind
/// a door.
pub fn posed(c: &Clothes, pose: &Pose) -> Shape {
    let Body {
        mut shape,
        joints,
        weights,
    } = above(c);
    let bones = pose.bones();
    for (i, p) in shape.positions.iter_mut().enumerate() {
        let ([a, b, ..], [first, second, ..]) = (joints[i], weights[i]);
        let bone = bones[a as usize] * first + bones[b as usize] * second;
        *p = bone.transform_point3(Vec3::from(*p)).to_array();
        let n = &mut shape.normals[i];
        *n = bone
            .transform_vector3(Vec3::from(*n))
            .normalize_or(Vec3::Y)
            .to_array();
    }
    shape
}

pub fn mesh(c: &Clothes) -> Mesh {
    let mut b = above(c);
    for i in 0..2 {
        leg(&mut b, c, i);
    }
    pack(&mut b, c);
    let Body {
        shape,
        joints,
        weights,
    } = b;
    shape
        .mesh()
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_JOINT_INDEX,
            VertexAttributeValues::Uint16x4(joints),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, weights)
}

fn leg(b: &mut Body, c: &Clothes, i: usize) {
    let out = [-1.0, 1.0][i];
    let x = 0.095 * out;
    b.colour(c.trousers);
    b.over(
        &[
            ring(0.088 * out, 0.96, 0.005, 0.082, 0.100),
            ring(0.090 * out, 0.86, 0.004, 0.086, 0.098),
            ring(0.092 * out, 0.72, 0.0, 0.076, 0.086),
            ring(x, 0.58, -0.004, 0.064, 0.071),
            ring(x, 0.53, -0.006, 0.060, 0.066),
            ring(x, 0.49, -0.006, 0.059, 0.065),
            ring(x, 0.45, -0.002, 0.057, 0.063),
            ring(x, 0.36, 0.010, 0.058, 0.065),
            ring(x, 0.22, 0.014, 0.053, 0.058),
            ring(x, 0.10, 0.012, 0.055, 0.062),
            ring(x, 0.065, 0.010, 0.056, 0.064),
        ],
        2.2,
    );
    let hip = blend(HIPS, THIGH[i], 0.90, 0.07);
    let knee = blend(THIGH[i], SHIN[i], 0.49, 0.06);
    b.hang(|p| if p.y > 0.75 { hip(p) } else { knee(p) });
    b.colour(c.shoes);
    // Lying down, from the heel to the toes.
    let sole = [
        (0.074, 0.0, 0.0),
        (0.070, 0.030, 0.036),
        (0.055, 0.040, 0.048),
        (0.000, 0.043, 0.050),
        (-0.060, 0.046, 0.040),
        (-0.120, 0.047, 0.031),
        (-0.160, 0.038, 0.026),
        (-0.178, 0.020, 0.018),
        (-0.181, 0.0, 0.0),
    ];
    let middle = Vec3::new(x, 0.04, -0.05);
    b.shape.grid(sole.len(), 17, middle, |r, k| {
        let (z, wide, tall) = sole[r];
        let (sin, cos) = (TAU * (k % 16) as f32 / 16.0).sin_cos();
        // Flat below.
        let y = if sin < 0.0 { sin * 0.45 } else { sin * 1.55 };
        Vec3::new(x + cos * wide + 0.008 * out, 0.022 + y * tall, z)
    });
    b.hang(|_| (FOOT[i], FOOT[i], 0.0));
}

fn arm(b: &mut Body, c: &Clothes, i: usize) {
    let out = [-1.0, 1.0][i];
    b.colour(c.jacket);
    b.over(
        &[
            ring(0.165 * out, 1.435, 0.010, 0.030, 0.045),
            ring(0.180 * out, 1.415, 0.010, 0.054, 0.066),
            ring(0.190 * out, 1.370, 0.010, 0.058, 0.070),
            ring(0.196 * out, 1.280, 0.011, 0.052, 0.062),
            ring(0.202 * out, 1.170, 0.014, 0.047, 0.055),
            ring(0.205 * out, 1.115, 0.015, 0.046, 0.054),
            ring(0.206 * out, 1.060, 0.012, 0.046, 0.053),
            ring(0.209 * out, 0.960, 0.006, 0.042, 0.047),
            ring(0.211 * out, 0.885, 0.002, 0.040, 0.044),
            ring(0.211 * out, 0.868, 0.002, 0.037, 0.041),
        ],
        2.1,
    );
    let elbow = blend(ARM[i], FOREARM[i], 1.115, 0.055);
    // The shoulder's top stays with the chest.
    b.hang(|p| {
        if p.y > 1.40 {
            (ARM[i], CHEST, ((p.y - 1.40) / 0.06).clamp(0.0, 0.5))
        } else {
            elbow(p)
        }
    });
    b.colour(c.skin);
    // The palm faces the leg, so a hand is deep and thin.
    b.over(
        &[
            ring(0.211 * out, 0.890, 0.002, 0.023, 0.029),
            ring(0.212 * out, 0.860, 0.001, 0.020, 0.032),
            ring(0.212 * out, 0.825, 0.000, 0.018, 0.042),
            ring(0.212 * out, 0.795, 0.000, 0.016, 0.042),
        ],
        2.4,
    );
    let thumb = [
        Vec3::new(0.211 * out, 0.850, -0.022),
        Vec3::new(0.209 * out, 0.825, -0.048),
        Vec3::new(0.207 * out, 0.802, -0.070),
        Vec3::new(0.206 * out, 0.794, -0.077),
        Vec3::new(0.206 * out, 0.791, -0.080),
    ];
    b.shape.bar(&thumb, 8, |k| {
        Vec2::splat([0.014, 0.012, 0.010, 0.006, 0.0005][k])
    });
    b.hang(|_| (FOREARM[i], FOREARM[i], 0.0));
    for (k, long) in [0.070, 0.082, 0.078, 0.060].into_iter().enumerate() {
        let z = -0.031 + 0.0205 * k as f32;
        // It begins inside the palm, closed, so a bent finger has a knuckle.
        let path = [-0.13, -0.06, 0.4, 0.85, 0.97, 1.0]
            .map(|t| Vec3::new(0.212 * out, 0.800 - long * t, z));
        b.shape.bar(&path, 7, |k| {
            Vec2::splat([0.001, 0.0105, 0.0100, 0.0085, 0.005, 0.0005][k])
        });
    }
    b.hang(|_| (FINGERS[i], FINGERS[i], 0.0));
}

fn trunk(b: &mut Body, c: &Clothes) {
    b.colour(c.jacket);
    b.over(
        &[
            ring(0.0, 0.875, 0.004, 0.172, 0.118),
            ring(0.0, 0.880, 0.004, 0.182, 0.126),
            ring(0.0, 0.960, 0.005, 0.176, 0.124),
            ring(0.0, 1.050, 0.008, 0.164, 0.116),
            ring(0.0, 1.140, 0.008, 0.168, 0.118),
            ring(0.0, 1.250, 0.006, 0.184, 0.126),
            ring(0.0, 1.340, 0.008, 0.192, 0.122),
            ring(0.0, 1.400, 0.012, 0.180, 0.106),
            ring(0.0, 1.440, 0.014, 0.135, 0.084),
            ring(0.0, 1.468, 0.014, 0.080, 0.070),
            ring(0.0, 1.510, 0.010, 0.066, 0.068),
            ring(0.0, 1.515, 0.010, 0.056, 0.058),
        ],
        2.5,
    );
    // The zip.
    b.colour(0x2a2a2c);
    let zip: Vec<Vec3> = [
        (0.90, -0.121),
        (0.96, -0.119),
        (1.05, -0.108),
        (1.14, -0.110),
        (1.25, -0.120),
        (1.34, -0.114),
        (1.40, -0.094),
        (1.44, -0.070),
        (1.49, -0.057),
    ]
    .map(|(y, z)| Vec3::new(0.0, y, z))
    .to_vec();
    b.shape.tube(&zip, 0.006, 6);
    let waist = blend(CHEST, HIPS, 1.06, 0.10);
    b.hang(waist);
}

fn pack(b: &mut Body, c: &Clothes) {
    b.colour(c.pack);
    b.over(
        &[
            ring(0.0, 0.985, 0.215, 0.120, 0.060),
            ring(0.0, 1.000, 0.215, 0.145, 0.082),
            ring(0.0, 1.120, 0.220, 0.150, 0.092),
            ring(0.0, 1.300, 0.215, 0.146, 0.086),
            ring(0.0, 1.400, 0.205, 0.130, 0.072),
            ring(0.0, 1.430, 0.200, 0.090, 0.045),
        ],
        3.4,
    );
    // A pocket, and a rolled mat below.
    b.over(
        &[
            ring(0.0, 1.030, 0.300, 0.095, 0.022),
            ring(0.0, 1.040, 0.300, 0.105, 0.032),
            ring(0.0, 1.170, 0.300, 0.105, 0.030),
            ring(0.0, 1.185, 0.300, 0.095, 0.020),
        ],
        3.4,
    );
    b.colour(0x59656b);
    let mat = [-0.215, -0.205, 0.205, 0.215].map(|x| Vec3::new(x, 0.925, 0.215));
    b.shape
        .bar(&mat, 14, |k| Vec2::splat([0.030, 0.060, 0.060, 0.030][k]));
    b.colour(0x26221e);
    for side in [-1.0, 1.0] {
        let strap = [
            (0.075, 1.40, 0.150),
            (0.088, 1.462, 0.060),
            (0.095, 1.452, -0.030),
            (0.105, 1.380, -0.112),
            (0.118, 1.270, -0.128),
            (0.142, 1.160, -0.096),
            (0.172, 1.090, 0.000),
            (0.140, 1.050, 0.140),
        ]
        .map(|(x, y, z)| Vec3::new(x * side, y, z));
        b.shape.bar(&strap, 8, |_| Vec2::new(0.022, 0.008));
    }
    b.hang(|_| (PACK, PACK, 0.0));
}
