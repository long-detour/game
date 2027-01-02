//! The track and the land round it, all made before the first picture: a strip that follows the lap
//! exactly, in pieces of a hundred metres, and a square grid that dips under it.

use crate::{
    look::{FOR_PAINT, NOT_MIRRORED, Skins},
    world::{ComesAgain, TheRoad, TheTrack},
};
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::RenderLayers,
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use road::{
    Road,
    lap::{BESIDE, Lap},
};

/// Metres along between the strip's points, and how many rows make a piece.
const ALONG: f32 = 2.5;
const ROWS: usize = 40;
/// Where the strip has its points: shares of the asphalt's half, and then `BESIDE`.
const PAVED: [f32; 6] = [0.0, 0.25, 0.5, 0.75, 0.94, 1.0];

/// The grid's squares, and how many of them make a piece to each side.
const SQUARE: f32 = 10.0;
const PIECE: i32 = 24;
/// How far past the lap's box the land goes, metres.
const PAST: f32 = 400.0;

/// How high the land is at a place of the lap's, and how it leans.
type Lies<'a> = &'a dyn Fn(Vec3) -> (f32, Vec3);

pub fn lay(
    mut commands: Commands,
    (world, track): (Res<TheRoad>, Res<TheTrack>),
    skins: Res<Skins>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let road = &track.road;
    let Some(lap) = road.lap() else { return };
    let pieces = (lap.length() / (ALONG * ROWS as f32)).round() as usize;
    let step = lap.length() / (pieces * ROWS) as f32;
    for piece in 0..pieces {
        let from = (piece * ROWS) as f32 * step;
        let at = road.at(from).pos;
        let mesh = meshes.add(strip(road, lap, from, step, at));
        // For your eyes, and for what your car's paint mirrors: a picture can't be drawn with itself in it.
        for (skin, layer) in [(&skins.lap, NOT_MIRRORED), (&skins.lap_beside, FOR_PAINT)] {
            commands.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(skin.clone()),
                track.lies * Transform::from_translation(at),
                ComesAgain,
                NotShadowCaster,
                RenderLayers::layer(layer),
            ));
        }
    }
    // Beside the miles it passes into their land.
    let back = track.lies.rotation.inverse();
    let lies = |p: Vec3| {
        let there = track.lies * p;
        let ground = world.0.ground(there.x, there.z);
        let y = ground.height - track.lies.translation.y;
        (y, back * ground.normal)
    };
    let (low, high) = corners(road, lap.length());
    for i in low.x..high.x {
        for j in low.y..high.y {
            let at = Vec3::new(i as f32, 0.0, j as f32) * SQUARE * PIECE as f32;
            commands.spawn((
                Mesh3d(meshes.add(land(road, lap, at, &lies))),
                MeshMaterial3d(skins.land.clone()),
                track.lies * Transform::from_translation(at),
                ComesAgain,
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

fn strip(road: &Road, lap: &Lap, from: f32, step: f32, at: Vec3) -> Mesh {
    let mut sheet = Sheet::default();
    for row in 0..=ROWS {
        let s = from + row as f32 * step;
        let frame = road.at(s);
        let right = Vec3::new(frame.right.x, 0.0, frame.right.z).normalize();
        let (half, bend) = (frame.half_width, lap.edges(s).bend);
        for side in [-1.0f32, 1.0] {
            let reach = lap.reach(s, side);
            let paved = PAVED.iter().map(|share| share * half);
            let all = paved.chain(BESIDE.iter().map(|out| half + out));
            let mut row: Vec<f32> = all.map(|out| out.min(reach) * side).collect();
            if side < 0.0 {
                row.reverse();
            }
            for lateral in row {
                let mut p = frame.pos + right * lateral;
                let (y, normal) = lap.lies(p.x, p.z);
                p.y = y;
                sheet.normals.push(normal);
                let out = lateral.abs();
                if out > reach - 0.5 {
                    p.y -= 0.6;
                }
                sheet.positions.push(p - at);
                // Before the start line it's counted backwards from there, or its paint would end at 0.
                let along = if from > lap.length() - 600.0 {
                    s - lap.length()
                } else {
                    s
                };
                sheet.uvs.push(Vec2::new(lateral, along));
                sheet.edges.push(Vec2::new(half, bend));
            }
        }
    }
    let wide = (PAVED.len() + BESIDE.len()) * 2;
    sheet.mesh(wide)
}

fn land(road: &Road, lap: &Lap, at: Vec3, lies: Lies) -> Mesh {
    let mut sheet = Sheet::default();
    for j in 0..=PIECE {
        for i in 0..=PIECE {
            let p = at + Vec3::new(i as f32, 0.0, j as f32) * SQUARE;
            let (s, lateral) = road.nearest(p.x, p.z);
            let inside = lap.reach_near(s, lateral.signum());
            let under = ((inside - 4.0 - lateral.abs()) / 4.0).clamp(0.0, 1.0);
            let (y, normal) = lies(p);
            let y = y - 0.12 - 1.5 * under;
            sheet.normals.push(normal);
            sheet.positions.push(Vec3::new(p.x, y, p.z) - at);
            sheet.uvs.push(Vec2::new(99.0, 0.0));
        }
    }
    sheet.mesh(PIECE as usize + 1)
}

/// Rows of points, which lie round a place.
#[derive(Default)]
struct Sheet {
    positions: Vec<Vec3>,
    normals: Vec<Vec3>,
    uvs: Vec<Vec2>,
    /// Only the strip's: half the asphalt's width, and how it bends. `Track` in track.wesl.
    edges: Vec<Vec2>,
}

impl Sheet {
    fn mesh(self, wide: usize) -> Mesh {
        let count = self.positions.len();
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
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
        .with_inserted_indices(Indices::U32(indices));
        if !self.edges.is_empty() {
            mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, self.edges);
        }
        mesh
    }
}
