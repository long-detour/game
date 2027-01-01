//! The track and the land round it, all made before the first picture: a strip that follows the lap
//! exactly, in pieces of a hundred metres, and a square grid that dips under it.

use crate::{
    look::{NOT_MIRRORED, Skins},
    world::TheRoad,
};
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::RenderLayers,
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use road::Road;

/// Metres along between the strip's points, and how many rows make a piece.
const ALONG: f32 = 2.5;
const ROWS: usize = 40;
/// Where the strip has its points: shares of the asphalt's half, then metres past its edge.
const PAVED: [f32; 6] = [0.0, 0.25, 0.5, 0.75, 0.94, 1.0];
const BESIDE: [f32; 7] = [0.4, 1.3, 3.0, 5.0, 8.0, 11.0, 14.0];

/// The grid's squares, and how many of them make a piece to each side.
const SQUARE: f32 = 10.0;
const PIECE: i32 = 24;
/// How far past the lap's box the land goes, metres.
const PAST: f32 = 400.0;

pub fn lay(
    mut commands: Commands,
    road: Res<TheRoad>,
    skins: Res<Skins>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let road = &road.0;
    let Some(lap) = road.lap() else { return };
    let pieces = (lap.length() / (ALONG * ROWS as f32)).round() as usize;
    let step = lap.length() / (pieces * ROWS) as f32;
    for piece in 0..pieces {
        let from = (piece * ROWS) as f32 * step;
        let at = road.at(from).pos;
        commands.spawn((
            Mesh3d(meshes.add(strip(road, from, step, at))),
            MeshMaterial3d(skins.ground.clone()),
            Transform::from_translation(at),
            NotShadowCaster,
            // A picture can't be drawn with itself in it.
            RenderLayers::layer(NOT_MIRRORED),
        ));
    }
    let (low, high) = corners(road, lap.length());
    for i in low.x..high.x {
        for j in low.y..high.y {
            let at = Vec3::new(i as f32, 0.0, j as f32) * SQUARE * PIECE as f32;
            commands.spawn((
                Mesh3d(meshes.add(land(road, at))),
                MeshMaterial3d(skins.land.clone()),
                Transform::from_translation(at),
                NotShadowCaster,
            ));
        }
    }
}

/// The first and past the last piece of land.
fn corners(road: &Road, length: f32) -> (IVec2, IVec2) {
    let places = (0..(length / 10.0) as i32).map(|i| road.at(i as f32 * 10.0).pos.xz());
    let (low, high) = places.fold((Vec2::MAX, Vec2::MIN), |(low, high), p| {
        (low.min(p), high.max(p))
    });
    let wide = SQUARE * PIECE as f32;
    (
        ((low - PAST) / wide).floor().as_ivec2(),
        ((high + PAST) / wide).ceil().as_ivec2(),
    )
}

/// How far the strip goes to this side: on the inside of a tight bend, not past the bend's middle.
fn reach(half: f32, curvature: f32, side: f32) -> f32 {
    let most = half + BESIDE[BESIDE.len() - 1];
    most.min(0.85 / (curvature * side).max(1e-4))
}

fn strip(road: &Road, from: f32, step: f32, at: Vec3) -> Mesh {
    let mut sheet = Sheet::default();
    for row in 0..=ROWS {
        let s = from + row as f32 * step;
        let frame = road.at(s);
        let right = Vec3::new(frame.right.x, 0.0, frame.right.z).normalize();
        let half = frame.half_width;
        for side in [-1.0f32, 1.0] {
            let reach = reach(half, frame.curvature, side);
            let paved = PAVED.iter().map(|share| share * half);
            let all = paved.chain(BESIDE.iter().map(|out| half + out));
            let mut row: Vec<f32> = all.map(|out| out.min(reach) * side).collect();
            if side < 0.0 {
                row.reverse();
            }
            for lateral in row {
                let mut p = frame.pos + right * lateral;
                p.y = road.height(p.x, p.z);
                let out = lateral.abs();
                if out > reach - 0.5 {
                    p.y -= 0.6;
                }
                sheet.positions.push(p - at);
                // The long road's asphalt ends at 3.7 metres, and its pictures go by that.
                let drawn = out.min(half) / half * 3.7 + (out - half).max(0.0);
                sheet.uvs.push(Vec2::new(drawn * side, s));
            }
        }
    }
    let wide = (PAVED.len() + BESIDE.len()) * 2;
    sheet.mesh(road, at, wide)
}

fn land(road: &Road, at: Vec3) -> Mesh {
    let mut sheet = Sheet::default();
    for j in 0..=PIECE {
        for i in 0..=PIECE {
            let p = at + Vec3::new(i as f32, 0.0, j as f32) * SQUARE;
            let (s, lateral) = road.nearest(p.x, p.z);
            let frame = road.at(s);
            let inside = reach(frame.half_width, frame.curvature, lateral.signum());
            let under = ((inside - 4.0 - lateral.abs()) / 4.0).clamp(0.0, 1.0);
            let y = road.height(p.x, p.z) - 0.12 - 1.5 * under;
            sheet.positions.push(Vec3::new(p.x, y, p.z) - at);
            sheet.uvs.push(Vec2::new(99.0, 0.0));
        }
    }
    sheet.mesh(road, at, PIECE as usize + 1)
}

/// Rows of points, which lie round a place.
#[derive(Default)]
struct Sheet {
    positions: Vec<Vec3>,
    uvs: Vec<Vec2>,
}

impl Sheet {
    fn mesh(self, road: &Road, at: Vec3, wide: usize) -> Mesh {
        let count = self.positions.len();
        let normals: Vec<Vec3> = self
            .positions
            .iter()
            .map(|p| road.ground(p.x + at.x, p.z + at.z).normal)
            .collect();
        let mut indices = Vec::with_capacity(count * 6);
        for a in (0..count - wide).filter(|a| a % wide + 1 < wide) {
            let (b, a) = ((a + wide) as u32, a as u32);
            // Which way the rows run decides which side is up.
            let [p, q, r] = [a, a + 1, b].map(|i| self.positions[i as usize]);
            if (q - p).cross(r - p).y > 0.0 {
                indices.extend([a, a + 1, b, b, a + 1, b + 1]);
            } else {
                indices.extend([a, b, a + 1, a + 1, b, b + 1]);
            }
        }
        // All of it in what light there is, no woods, no puddles, and no lake near.
        let colours = vec![Vec4::new(1.0, 1.0, 0.0, 1.0); count];
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
        .with_inserted_indices(Indices::U32(indices))
    }
}
