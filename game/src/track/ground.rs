//! The track and the land round it, in pieces: a strip that follows the lap
//! exactly, a hundred metres to a piece, and a square grid that dips under it.

use crate::{
    look::{FOR_PAINT, NOT_MIRRORED, Skins, WIDE},
    world::TheTrack,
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

/// Metres between two rows of the strip's points.
fn step(lap: &Lap) -> f32 {
    let pieces = (lap.length() / (ALONG * ROWS as f32)).round();
    lap.length() / (pieces * ROWS as f32)
}

/// Where the strip's pieces begin, metres along.
pub fn strips(lap: &Lap) -> impl Iterator<Item = f32> {
    let long = step(lap) * ROWS as f32;
    (0..(lap.length() / long).round() as usize).map(move |i| i as f32 * long)
}

/// One of them, being laid row by row.
pub struct Strip {
    from: f32,
    at: Vec3,
    rows: std::ops::RangeInclusive<usize>,
    sheet: Sheet,
}

impl Strip {
    pub fn new(road: &Road, from: f32) -> Self {
        Self {
            from,
            at: road.at(from).pos,
            rows: 0..=ROWS,
            sheet: Sheet::default(),
        }
    }

    /// Lays one more row, and says whether that was the last.
    pub fn step(&mut self, road: &Road) -> bool {
        if let (Some(row), Some(lap)) = (self.rows.next(), road.lap()) {
            let s = self.from + row as f32 * step(lap);
            lay(&mut self.sheet, road, lap, (s, self.from, self.at));
        }
        self.rows.is_empty()
    }

    fn mesh(self) -> Mesh {
        self.sheet.mesh((PAVED.len() + BESIDE.len()) * 2)
    }

    /// Once it's whole. It lies as `lies` says.
    pub fn spawn(
        self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        skins: &Skins,
        lies: Transform,
    ) -> Vec<Entity> {
        let at = self.at;
        let mesh = meshes.add(self.mesh());
        // For your eyes, and for what your car's paint mirrors: a picture can't be drawn with itself in it.
        let both = [(&skins.lap, NOT_MIRRORED), (&skins.lap_beside, FOR_PAINT)];
        both.map(|(skin, layer)| {
            let strip = commands.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(skin.clone()),
                lies * Transform::from_translation(at),
                NotShadowCaster,
                RenderLayers::layer(layer),
            ));
            strip.id()
        })
        .into()
    }
}

/// The pieces of land, and where their middles are.
pub fn lands(track: &TheTrack, lap: &Lap) -> impl Iterator<Item = (IVec2, Vec3)> {
    let (low, high) = corners(&track.road, lap.length());
    let half = Vec3::new(0.5, 0.0, 0.5) * SQUARE * PIECE as f32;
    let needed = |at: &IVec2| {
        let corners = [IVec2::ZERO, IVec2::X, IVec2::Y, IVec2::ONE];
        corners
            .iter()
            .any(|by| is_needed(track, corner(*at + by).translation))
    };
    (low.x..high.x)
        .flat_map(move |i| (low.y..high.y).map(move |j| IVec2::new(i, j)))
        .filter(needed)
        .map(move |at| (at, corner(at).translation + half))
}

/// Beside the miles their own land is drawn, and finer. Only past its end there has to be more.
fn is_needed(track: &TheTrack, p: Vec3) -> bool {
    track.is_alone() || (track.lies * p).x < -WIDE
}

pub fn corner(at: IVec2) -> Transform {
    Transform::from_translation(Vec3::new(at.x as f32, 0.0, at.y as f32) * SQUARE * PIECE as f32)
}

/// One of them. Whoever asks for it says how it lies.
pub fn land(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    skins: &Skins,
    (world, track): (&Road, &TheTrack),
    at: IVec2,
) -> Entity {
    // Beside the miles it passes into their land.
    let back = track.lies.rotation.inverse();
    let lies = |p: Vec3| {
        let there = track.lies * p;
        let ground = world.ground(there.x, there.z);
        let y = ground.height - track.lies.translation.y;
        (y, back * ground.normal)
    };
    let mesh = land_mesh(track, corner(at).translation, &lies);
    let land = commands.spawn((
        Mesh3d(meshes.add(mesh)),
        MeshMaterial3d(skins.land.clone()),
        NotShadowCaster,
    ));
    land.id()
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

/// One row of a strip that begins at `from`, whose points are counted from `at`.
fn lay(sheet: &mut Sheet, road: &Road, lap: &Lap, (s, from, at): (f32, f32, Vec3)) {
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

fn land_mesh(track: &TheTrack, at: Vec3, lies: Lies) -> Mesh {
    let road = &track.road;
    let mut sheet = Sheet::default();
    for j in 0..=PIECE {
        for i in 0..=PIECE {
            let p = at + Vec3::new(i as f32, 0.0, j as f32) * SQUARE;
            let (s, lateral) = road.nearest(p.x, p.z);
            let inside = road
                .lap()
                .map_or(0.0, |lap| lap.reach_near(s, lateral.signum()));
            let under = ((inside - 4.0 - lateral.abs()) / 4.0).clamp(0.0, 1.0);
            let (y, normal) = lies(p);
            let y = y - 0.12 - 1.5 * under;
            sheet.normals.push(normal);
            sheet.positions.push(Vec3::new(p.x, y, p.z) - at);
            sheet.uvs.push(Vec2::new(99.0, 0.0));
            sheet.needed.push(is_needed(track, p));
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
    /// Only the land's: a square is drawn if one of its corners is needed.
    needed: Vec<bool>,
}

impl Sheet {
    fn mesh(self, wide: usize) -> Mesh {
        let count = self.positions.len();
        let mut indices = Vec::with_capacity(count * 6);
        let needed = |a: usize| {
            let all = [a, a + 1, a + wide, a + wide + 1];
            self.needed.is_empty() || all.iter().any(|&i| self.needed[i])
        };
        for a in (0..count - wide).filter(|a| a % wide + 1 < wide && needed(*a)) {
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
