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
use road::{Road, Surface};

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
        let middle = (eye / CELL).floor().as_ivec2();
        if self.middle == Some(middle) {
            return;
        }
        self.middle = Some(middle);
        let half = CELLS / 2;
        for j in middle.y - half..middle.y + half {
            let mut changed = false;
            for i in middle.x - half..middle.x + half {
                let cell = IVec2::new(i, j);
                let slot = slot(cell);
                if self.owners[slot] != cell {
                    self.owners[slot] = cell;
                    self.cells[slot] = look(road, lie, cell.as_vec2() * CELL);
                    changed = true;
                }
            }
            if changed {
                self.write(j, queue);
            }
        }
    }

    fn write(&self, row: i32, queue: &RenderQueue) {
        let first = slot(IVec2::new(0, row));
        let cells = &self.cells[first..first + CELLS as usize];
        let bytes: Vec<u8> = cells
            .iter()
            .flat_map(|cell| cell.to_array())
            .flat_map(f32::to_le_bytes)
            .collect();
        queue.write_buffer(&self.buffer, (first * BYTES) as u64, &bytes);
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

fn look(road: &Road, lie: &mut Lie, p: Vec2) -> Vec4 {
    let ground = road.ground(p.x, p.y);
    let out = ground.lateral.abs();
    let bare = Vec4::new(ground.height, 0.0, 0.0, 0.0);
    if ground.surface != Surface::Grass || ground.normal.y < 0.75 || out > END {
        return bare;
    }
    let (dry, clump) = meadow(p.x, p.y);
    // A ragged start at the gravel, and at the other end they leave one by one.
    let starts = smooth(4.2, 8.0, out + 0.6 * clump);
    let ends = 1.0 - smooth(THINS, END, out);
    let drawn = lie.drawn(p.x, p.y).filter(|_| out > 19.0);
    let height = drawn.map_or(ground.height, |(height, _)| height);
    let sun = lie.sun(road, p.x, p.y) * lie.woods(p.x, height + 0.2, p.y, 2.0);
    let grows = starts * ends * (0.78 + 0.22 * clump);
    Vec4::new(height, grows, sun, dry)
}
