//! The mesh that a mile's things are put together in.

use super::sheet::SHEET;
use crate::lettering::Point;
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

/// A mesh being put together; `turn` and `at` place what's added.
#[derive(Default)]
pub struct Parts {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub colours: Vec<[f32; 4]>,
    pub indices: Vec<u32>,
}

impl Parts {
    pub fn quad(
        &mut self,
        place: Transform,
        corners: [Vec3; 4],
        uvs: [[f32; 2]; 4],
        colour: [f32; 3],
    ) {
        let first = self.positions.len() as u32;
        let normal = (corners[1] - corners[0]).cross(corners[3] - corners[0]);
        let normal = place.rotation * normal.normalize();
        for (corner, uv) in corners.into_iter().zip(uvs) {
            self.positions.push(place.transform_point(corner).into());
            self.normals.push(normal.into());
            self.uvs.push(uv);
            self.colours.push([colour[0], colour[1], colour[2], 1.0]);
        }
        let quad = [0, 1, 2, 0, 2, 3];
        self.indices.extend(quad.map(|i| first + i));
    }

    pub fn block(&mut self, place: Transform, from: Vec3, to: Vec3, colour: [f32; 3]) {
        let v = |x: u8, y: u8, z: u8| {
            let pick = |high, a, b| if high == 1 { b } else { a };
            Vec3::new(
                pick(x, from.x, to.x),
                pick(y, from.y, to.y),
                pick(z, from.z, to.z),
            )
        };
        for corners in [
            [v(0, 0, 1), v(1, 0, 1), v(1, 1, 1), v(0, 1, 1)],
            [v(1, 0, 0), v(0, 0, 0), v(0, 1, 0), v(1, 1, 0)],
            [v(1, 0, 1), v(1, 0, 0), v(1, 1, 0), v(1, 1, 1)],
            [v(0, 0, 0), v(0, 0, 1), v(0, 1, 1), v(0, 1, 0)],
            [v(0, 1, 1), v(1, 1, 1), v(1, 1, 0), v(0, 1, 0)],
            [v(0, 0, 0), v(1, 0, 0), v(1, 0, 1), v(0, 0, 1)],
        ] {
            self.quad(place, corners, [[0.0; 2]; 4], colour);
        }
    }

    /// A flat shape facing +Z, cut from the sheet; `outline` in metres, and in the sheet's pixels.
    pub fn face(&mut self, place: Transform, half: Vec2, z: f32, on_sheet: (Point, Point)) {
        let ((u0, v0), (u1, v1)) = on_sheet;
        let uv = |u: f32, v: f32| [u / SHEET as f32, v / SHEET as f32];
        self.quad(
            place,
            [
                Vec3::new(-half.x, -half.y, z),
                Vec3::new(half.x, -half.y, z),
                Vec3::new(half.x, half.y, z),
                Vec3::new(-half.x, half.y, z),
            ],
            [uv(u0, v1), uv(u1, v1), uv(u1, v0), uv(u0, v0)],
            [1.0; 3],
        );
    }

    pub fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colours)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}
