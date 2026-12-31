//! What the train is made of: the engine, a coach, their lights, and the bridge the rails lie on.

use super::line::{HIGH, Line};
use crate::car_body::{Shape, hex};
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

/// Half a car: wide and long. And its floor and its roof, over the rails.
const HALF: Vec2 = Vec2::new(1.42, 11.9);
const FLOOR: f32 = 1.0;
const ROOF: f32 = 3.95;
/// Windows on each side of a coach, metres from one to the next, and half of one.
const WINDOWS: usize = 9;
const APART: f32 = 2.36;
const PANE: Vec2 = Vec2::new(0.82, 0.52);
const PANE_Y: f32 = 2.65;

/// What a sheet of light is, for the shader.
const WINDOW: f32 = 1.0;
const LAMP: f32 = 2.0;
const TAIL: f32 = 3.0;
const STREAK: f32 = 4.0;
/// Pieces of one streak on the water.
const PARTS: u32 = 8;

#[derive(Default)]
struct Sheets {
    at: Vec<Vec3>,
    what: Vec<Vec3>,
    uvs: Vec<Vec2>,
    indices: Vec<u32>,
}

impl Sheets {
    fn pane(&mut self, at: Vec3, half: Vec2, what: Vec3) {
        let first = self.at.len() as u32;
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            self.at.push(at + Vec3::new(0.0, y * half.y, x * half.x));
            self.what.push(what);
            self.uvs.push(Vec2::new(x, y));
        }
        self.indices.extend([0, 1, 2, 0, 2, 3].map(|i| first + i));
    }

    /// All at one place: the shader lays it on the water, towards whoever looks.
    fn streak(&mut self, at: Vec3, bright: f32) {
        let first = self.at.len() as u32;
        for i in 0..=PARTS {
            for y in [-1.0, 1.0] {
                self.at.push(at.with_y(-HIGH));
                self.what.push(Vec3::new(STREAK, HIGH + at.y, bright));
                self.uvs.push(Vec2::new(i as f32 / PARTS as f32, y));
            }
            if i < PARTS {
                let q = first + i * 2;
                self.indices.extend([q, q + 2, q + 1, q + 1, q + 2, q + 3]);
            }
        }
    }

    fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.at)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.what)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}

/// Its body and its lights. It goes along -Z, and the rails are at 0.
pub fn car(engine: bool) -> (Mesh, Mesh) {
    let (mut s, mut lights) = (Shape::default(), Sheets::default());
    let long = HALF.y * 2.0;
    // Dark red below the windows and cream round them, as they were once.
    let (low, high) = if engine {
        (hex(0x7a1f1a), hex(0x7a1f1a))
    } else {
        (hex(0x7a1f1a), hex(0xc9b48a))
    };
    let mut slab = |colour: LinearRgba, from: f32, to: f32, wide: f32, long: f32| {
        s.colour = colour;
        let size = Vec3::new(wide * 2.0, to - from, long);
        s.cuboid(Vec3::Y * (from + to) / 2.0, size);
    };
    slab(low, FLOOR, 2.0, HALF.x, long);
    slab(high, 2.0, 3.3, HALF.x - 0.01, long - 0.02);
    slab(low, 3.3, 3.55, HALF.x, long);
    slab(hex(0x4a4c4e), 3.55, ROOF, HALF.x - 0.18, long - 0.3);
    slab(hex(0x1a1918), 0.35, FLOOR, 1.1, long - 3.0);
    s.colour = hex(0x1a1918);
    for z in [-8.6, -6.2, 6.2, 8.6] {
        s.cuboid(Vec3::new(0.0, 0.46, z), Vec3::new(1.7, 0.92, 0.92));
    }
    for side in [-1.0f32, 1.0] {
        let x = side * (HALF.x + 0.02);
        let panes = if engine { 0 } else { WINDOWS };
        for i in 0..panes {
            let z = (i as f32 - (WINDOWS - 1) as f32 / 2.0) * APART;
            // Here and there somebody has turned the light off, or drawn the curtain.
            let bright = [1.0, 0.9, 1.0, 0.35, 1.0, 0.8, 1.0, 1.0, 0.55][i];
            let what = Vec3::new(WINDOW, side, bright);
            lights.pane(Vec3::new(x, PANE_Y, z), PANE, what);
            if side > 0.0 {
                lights.streak(Vec3::new(0.0, PANE_Y, z), bright);
            }
        }
        if engine {
            // The driver's, both ends alike.
            for z in [-10.6, 10.6] {
                let half = Vec2::new(0.55, 0.42);
                lights.pane(Vec3::new(x, 2.8, z), half, Vec3::new(WINDOW, side, 0.4));
            }
        }
    }
    let front = Vec3::new(0.0, 1.9, -HALF.y - 0.1);
    if engine {
        lights.pane(front, Vec2::ZERO, Vec3::X * LAMP);
        lights.streak(front, 2.5);
    } else {
        // Every coach has it, as any could be the last; the next one hides it.
        let back = Vec3::new(0.0, 1.5, HALF.y + 0.1);
        lights.pane(back, Vec2::ZERO, Vec3::X * TAIL);
    }
    (s.mesh(), lights.mesh())
}

/// The bridge its rails lie on, as the ground out there isn't quite even; where that's higher, it
/// hides it. In pieces, each with where it ends along Z.
pub fn bridges(line: &Line) -> Vec<(f32, Mesh)> {
    /// Places in one piece.
    const LONG: usize = 12;
    let last = line.places.len() - 1;
    (0..last)
        .step_by(LONG)
        .map(|from| {
            let to = (from + LONG).min(last);
            (line.places[to].z, bridge(&line.places[from..=to]))
        })
        .collect()
}

fn bridge(places: &[Vec3]) -> Mesh {
    /// How far its legs go down, metres: into the water.
    const DOWN: f32 = 11.0;
    let mut s = Shape {
        colour: hex(0x6b6458),
        ..default()
    };
    for pair in places.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let side = (b - a).cross(Vec3::Y).normalize();
        let deck = [a, b].map(|p| p + Vec3::NEG_Y * 0.45);
        s.bar(&deck, 4, |_| Vec2::new(2.3, 0.6));
        for at in [a, (a + b) / 2.0] {
            for out in [-1.0, 1.0] {
                // They stand a little apart below.
                let (top, foot) = (at + side * out * 1.2, at + side * out * 2.6);
                s.tube(
                    &[top + Vec3::NEG_Y * 0.4, foot + Vec3::NEG_Y * DOWN],
                    0.28,
                    4,
                );
            }
        }
    }
    s.mesh()
}
