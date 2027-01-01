//! What blades.wesl needs to know of the ground: a square of it round the eye, kept on the graphics
//! card. As we go, what's left behind is written over with what comes.

use crate::look::{lie::Lie, plants::meadow};
use bevy::{
    prelude::*,
    render::{
        render_resource::{Buffer, BufferDescriptor, BufferUsages},
        renderer::{RenderDevice, RenderQueue},
    },
};
use road::{Ground, HALF_WIDTH, Road, SHOULDER, Surface};
use std::ops::Range;

/// Cells along a side, and metres along a cell's. blades.wesl has them too.
const CELLS: i32 = 128;
const CELL: f32 = 0.5;
pub const WIDE: f32 = CELLS as f32 * CELL;
/// Metres from the middle of the road to where the blades end, and where they start to.
const END: f32 = 28.5;
const THINS: f32 = 21.0;
const BYTES: usize = size_of::<Vec4>();

pub struct Soil {
    pub buffer: Buffer,
    /// Height, how much grows (0 to 1), how much sun, how dry. Each cell is for the nearest place to
    /// the eye that's a whole number of squares from it.
    cells: Vec<Vec4>,
    /// Which place each is for now.
    owners: Vec<IVec2>,
    middle: Option<IVec2>,
}

fn slot(cell: IVec2) -> usize {
    let at = cell.rem_euclid(IVec2::splat(CELLS));
    (at.y * CELLS + at.x) as usize
}

impl Soil {
    pub fn new(device: &RenderDevice) -> Self {
        let many = (CELLS * CELLS) as usize;
        Self {
            buffer: device.create_buffer(&BufferDescriptor {
                label: Some("soil"),
                size: (many * BYTES) as u64,
                usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            cells: vec![Vec4::ZERO; many],
            owners: vec![IVec2::MAX; many],
            middle: None,
        }
    }

    /// Brings it up to date for an eye there.
    pub fn follow(&mut self, road: &Road, lie: &mut Lie, eye: Vec2, queue: &RenderQueue) {
        // Sideways two cells at a time: each such step writes into every row.
        let middle = (eye / CELL).floor().as_ivec2();
        let middle = IVec2::new(middle.x & !1, middle.y);
        if self.middle == Some(middle) {
            return;
        }
        self.middle = Some(middle);
        let half = CELLS / 2;
        for j in middle.y - half..middle.y + half {
            let mut changed = Vec::new();
            for i in middle.x - half..middle.x + half {
                let cell = IVec2::new(i, j);
                let slot = slot(cell);
                if self.owners[slot] != cell {
                    self.owners[slot] = cell;
                    self.cells[slot] = look(road, lie, cell.as_vec2() * CELL);
                    changed.push(slot);
                }
            }
            changed.sort_unstable();
            for run in changed.chunk_by(|a, b| a + 1 == *b) {
                self.write(run[0]..run[0] + run.len(), queue);
            }
        }
    }

    fn write(&self, slots: Range<usize>, queue: &RenderQueue) {
        let first = (slots.start * BYTES) as u64;
        let bytes: Vec<u8> = self.cells[slots]
            .iter()
            .flat_map(|cell| cell.to_array())
            .flat_map(f32::to_le_bytes)
            .collect();
        queue.write_buffer(&self.buffer, first, &bytes);
    }

    /// The lowest and highest ground in the square from `corner` on, if anything grows there.
    pub fn grows(&self, corner: Vec2, wide: f32) -> Option<(f32, f32)> {
        let first = (corner / CELL).floor().as_ivec2();
        let many = (wide / CELL) as i32;
        let cells = (0..=many)
            .flat_map(|j| (0..=many).map(move |i| slot(first + IVec2::new(i, j))))
            .map(|slot| self.cells[slot]);
        cells
            .clone()
            .any(|cell| cell.y > 0.0)
            .then(|| cells.fold((f32::MAX, f32::MIN), |(a, b), c| (a.min(c.x), b.max(c.x))))
    }
}

fn smooth(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// `noise` in light.wesl.
fn noise(p: Vec2) -> f32 {
    let fract = |v: Vec3| v - v.floor();
    let hash = |p: Vec2| {
        let q = fract(Vec3::new(p.x, p.y, p.x) * 0.1031);
        let q = q + q.dot(Vec3::new(q.y, q.z, q.x) + 33.33);
        let h = (q.x + q.y) * q.z;
        h - h.floor()
    };
    let i = p.floor();
    let f = p - i;
    let u = f * f * (3.0 - 2.0 * f);
    let low = hash(i).lerp(hash(i + Vec2::X), u.x);
    let high = hash(i + Vec2::Y).lerp(hash(i + Vec2::ONE), u.x);
    low.lerp(high, u.y)
}

/// Whether it's the road's own gravel, on which grass creeps in from outside, and not a lay-by.
fn creeps(road: &Road, ground: &Ground) -> bool {
    let frame = road.at(ground.s);
    let beyond = frame.pos + frame.right * ground.lateral.signum() * (HALF_WIDTH + SHOULDER + 0.2);
    road.ground(beyond.x, beyond.z).surface == Surface::Grass
}

fn look(road: &Road, lie: &mut Lie, p: Vec2) -> Vec4 {
    let ground = road.ground(p.x, p.y);
    let out = ground.lateral.abs();
    let bare = Vec4::new(ground.height, 0.0, 0.0, 0.0);
    // How far it is from the road's middle as far as the gravel goes: its edge in ground.wesl.
    let ragged = (noise(p * 0.63 + 3.0) - 0.5) * 2.1 + (noise(p * 0.11 + 7.0) - 0.5) * 1.5;
    let edge = out + ragged;
    if out < HALF_WIDTH + 0.6 || out > END || edge < 4.6 || ground.normal.y < 0.75 {
        return bare;
    }
    if ground.surface != Surface::Grass && !creeps(road, &ground) {
        return bare;
    }
    let (dry, clump) = meadow(p.x, p.y);
    // At the gravel it's short, but no lawn: ankle-high after a step. At the other end they leave one by one.
    let starts = smooth(3.9, 7.9, edge + 0.4 * clump).max(0.02);
    let ends = 1.0 - smooth(THINS, END, out);
    let drawn = lie.drawn(p.x, p.y).filter(|_| out > 19.0);
    let height = drawn.map_or(ground.height, |(height, _)| height);
    let sun = lie.sun(road, p.x, p.y) * lie.woods(p.x, height + 0.2, p.y, 2.0);
    // Cut often, it's short and never gets to be straw.
    let (mown, dry) = if road.mown(ground.s) {
        (0.35, dry * 0.3)
    } else {
        (1.0, dry)
    };
    let grows = starts * ends * (0.78 + 0.22 * clump) * mown;
    Vec4::new(height, grows, sun, dry)
}
