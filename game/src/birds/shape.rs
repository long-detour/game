//! What a bird is made of.

use super::flock::BIRDS;
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

/// The parts of a bird, as `birds.wesl` knows them.
const BODY: f32 = 0.0;
const WING: f32 = 1.0;
const LEG: f32 = 2.0;

/// Rings from the tail to the beak: how far along, how high, how wide and how thick.
const RINGS: [[f32; 4]; 8] = [
    [-0.27, 0.145, 0.045, 0.006],
    [-0.15, 0.155, 0.034, 0.018],
    [-0.06, 0.165, 0.062, 0.055],
    [0.06, 0.180, 0.068, 0.064],
    [0.14, 0.210, 0.040, 0.042],
    [0.19, 0.228, 0.036, 0.036],
    [0.225, 0.226, 0.012, 0.013],
    [0.275, 0.218, 0.002, 0.002],
];
const ROUND: u32 = 6;

/// From the shoulder over the wrist to the tip: how far out, the front edge and the back.
const ARM: [[f32; 3]; 4] = [
    [0.04, 0.11, -0.07],
    [0.24, 0.15, -0.05],
    [0.40, 0.09, -0.06],
    [0.52, -0.03, -0.07],
];

/// All birds, each at home: it looks along z, and its feet are at 0. uv: whose it is, and which part.
pub fn all() -> Mesh {
    let (mut places, mut normals, mut uvs, mut indices) = (vec![], vec![], vec![], vec![]);
    for bird in 0..BIRDS {
        let mut corner = |p: Vec3, n: Vec3, part: f32| {
            places.push(p.to_array());
            normals.push(n.normalize_or(Vec3::Y).to_array());
            uvs.push([bird as f32, part]);
            places.len() as u32 - 1
        };
        let mut four = |a: u32, b: u32, c: u32, d: u32| indices.extend([a, b, c, c, b, d]);
        let mut first = 0;
        for (i, [z, y, wide, thick]) in RINGS.into_iter().enumerate() {
            for k in 0..ROUND {
                let (sin, cos) = (k as f32 / ROUND as f32 * std::f32::consts::TAU).sin_cos();
                let p = Vec3::new(cos * wide, y + sin * thick, z);
                let id = corner(p, Vec3::new(cos * thick, sin * wide, 0.0), BODY);
                if i == 0 && k == 0 {
                    first = id;
                }
            }
        }
        for ring in 0..RINGS.len() as u32 - 1 {
            for k in 0..ROUND {
                let a = first + ring * ROUND;
                let next = (k + 1) % ROUND;
                four(a + k, a + next, a + ROUND + k, a + ROUND + next);
            }
        }
        for side in [-1.0, 1.0] {
            let edges = ARM.map(|[x, front, back]| {
                [front, back].map(|z| corner(Vec3::new(side * x, 0.205, z), Vec3::Y, WING))
            });
            for pair in edges.windows(2) {
                four(pair[0][0], pair[0][1], pair[1][0], pair[1][1]);
            }
            let leg = [[-0.006, 0.0], [0.006, 0.0], [-0.006, 0.13], [0.006, 0.13]]
                .map(|[x, y]| corner(Vec3::new(side * 0.026 + x, y, 0.01), Vec3::Z, LEG));
            four(leg[0], leg[1], leg[2], leg[3]);
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, places)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_indices(Indices::U32(indices))
}
