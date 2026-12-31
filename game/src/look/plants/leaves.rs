//! The meshes of plants and rocks.

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

/// A mesh of leaves on its way. What `normals` and `more` hold is up to the shader it's for.
#[derive(Default)]
pub struct Sheet {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub more: Vec<[f32; 2]>,
    pub colours: Vec<[f32; 4]>,
    pub indices: Vec<u32>,
}

/// The corners of a card, as places in its photograph.
pub const CARD: [[f32; 2]; 4] = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];

impl Sheet {
    /// Makes a card of the last four corners.
    pub fn close_card(&mut self) {
        let first = self.positions.len() as u32 - 4;
        self.indices
            .extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
    }

    pub fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, self.more)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colours)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}

struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn floats<const N: usize>(&mut self) -> [f32; N] {
        std::array::from_fn(|_| f32::from_le_bytes(self.take()))
    }
    fn take<const N: usize>(&mut self) -> [u8; N] {
        let (a, b) = self.0.split_at(N);
        self.0 = b;
        a.try_into().unwrap()
    }
}

/// Leaves and wood in one mesh; wood has no place in the photograph, so its uv is below 0.
/// `fuller`: see `turn_cards`.
pub fn plant_mesh(bin: &[u8], fuller: f32) -> (Mesh, f32) {
    let mut r = Reader(bin);
    let [_, half, ..] = r.floats::<7>();
    let mut sheet = Sheet::default();
    for wood in [false, true] {
        let first = sheet.positions.len() as u32;
        let (vertices, count) = (u32::from_le_bytes(r.take()), u32::from_le_bytes(r.take()));
        for _ in 0..vertices {
            let [x, y, z, nx, ny, nz, a, b, c, sway] = r.floats();
            sheet.positions.push([x, y, z]);
            sheet.normals.push([nx, ny, nz]);
            sheet.more.push([sway, 1.0]);
            if wood {
                sheet.uvs.push([-1.0, -1.0]);
                sheet.colours.push([a, b, c, 0.75]);
            } else {
                sheet.uvs.push([a, b]);
                sheet.colours.push([1.0, 1.0, 1.0, c]);
            }
        }
        if !wood && fuller > 0.0 {
            turn_cards(&mut sheet.positions, fuller);
        }
        for _ in 0..count {
            sheet
                .indices
                .push(first + u16::from_le_bytes(r.take()) as u32);
        }
    }
    (sheet.mesh(), half)
}

/// Tilts and widens the cards with leaves, so that none is seen only by its edge.
fn turn_cards(positions: &mut [[f32; 3]], fuller: f32) {
    for (i, card) in positions.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let corners: [Vec3; 4] = std::array::from_fn(|k| Vec3::from(card[k]));
        let middle = (corners[0] + corners[1] + corners[2] + corners[3]) * 0.25;
        let flat = (corners[1] - corners[0]).cross(corners[2] - corners[0]);
        // One that lies flat rolls about its branch, one that stands turns about the trunk.
        let axis = if flat.y.abs() > 0.7 * flat.length() {
            middle.with_y(0.0).normalize_or(Vec3::X)
        } else {
            Vec3::Y
        };
        let turn = (unit(i as u32, 7) - 0.5) * 2.4 * fuller;
        let turn = Quat::from_axis_angle(axis, turn + 0.3 * turn.signum());
        for (to, from) in card.iter_mut().zip(corners) {
            *to = (middle + turn * (from - middle) * (1.0 + 0.3 * fuller)).to_array();
        }
    }
}

/// A worn boulder, about a metre across: a ball cut by a few planes.
pub fn boulder(seed: u32) -> Mesh {
    let mut mesh = Sphere::new(1.0).mesh().ico(4).unwrap();
    let cuts: Vec<(Vec3, f32)> = (0..11)
        .map(|i| {
            let r = |k| unit(seed * 31 + i, k);
            let d = Vec3::new(r(1) - 0.5, r(2) - 0.4, r(3) - 0.5).normalize();
            (d, 0.52 + 0.3 * r(4))
        })
        .collect();
    let mut count = 0;
    if let Some(bevy::mesh::VertexAttributeValues::Float32x3(points)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
    {
        for p in points.iter_mut() {
            let mut v = Vec3::from(*p);
            for &(d, r) in &cuts {
                let over = v.dot(d) - r;
                if over > 0.0 {
                    v -= d * over * 0.93;
                }
            }
            let bump = (v.x * 9.0 + seed as f32).sin() * (v.y * 11.0).sin() * (v.z * 8.0).cos();
            *p = (v * (1.0 + 0.03 * bump) * Vec3::new(0.8, 0.62, 0.7)).to_array();
        }
        count = points.len();
    }
    mesh.compute_normals();
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, vec![[99.0f32, 0.0]; count]);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1.0f32, 1.0, 0.0, 1.0]; count]);
    mesh
}

/// 0 to 1, always the same for the same numbers.
pub fn unit(a: u32, b: u32) -> f32 {
    let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    ((h ^ (h >> 15)) >> 8) as f32 / 16_777_216.0
}
