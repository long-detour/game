//! What's on the signs. Every sign face of a mile is on one square picture.

use super::things::{BLACK, GREEN, ORANGE, WHITE, YELLOW};
use crate::lettering::{Plate, Point, text_width};

pub const SHEET: usize = 1024;

// Where each face is on the sheet, in pixels.
pub const MILE_FACE: (Point, Point) = ((0.0, 0.0), (1024.0, 640.0));
pub const BEND_LEFT: (Point, Point) = ((0.0, 660.0), (300.0, 960.0));
pub const BEND_RIGHT: (Point, Point) = ((320.0, 660.0), (620.0, 960.0));
pub const CHEVRON_LEFT: (Point, Point) = ((640.0, 660.0), (820.0, 885.0));
pub const CHEVRON_RIGHT: (Point, Point) = ((840.0, 660.0), (1020.0, 885.0));
/// The detour board's lines, one above the other on the sign, side by side here.
pub const DETOUR: [(Point, Point); 3] = [
    ((0.0, 962.0), (340.0, 1024.0)),
    ((342.0, 962.0), (682.0, 1024.0)),
    ((684.0, 962.0), (1024.0, 1024.0)),
];

/// How many rows are drawn at a time, and how often they halve until one is left.
const ROWS: usize = 8;
const HALVES: usize = ROWS.ilog2() as usize;

/// A mile's sheet on its way, a strip at a time: all at once it takes as long as several frames.
pub struct Drawing {
    /// The whole sheet and its first smaller sizes, as far as they're drawn.
    sizes: [Vec<u8>; HALVES],
    /// The next smaller size, from which the last ones are made.
    rest: Plate,
    drawn: usize,
}

impl Drawing {
    pub fn new() -> Self {
        let mut rest = Plate::new(SHEET / ROWS, SHEET / ROWS);
        rest.pixels.clear();
        let bytes = SHEET * SHEET * 4;
        Self {
            // The first has room for all the others, which go behind it in the end.
            sizes: std::array::from_fn(|i| {
                Vec::with_capacity(if i == 0 {
                    bytes * 4 / 3 + 4
                } else {
                    bytes >> (2 * i)
                })
            }),
            rest,
            drawn: 0,
        }
    }

    pub fn done(&self) -> bool {
        self.drawn == SHEET
    }

    /// Draws the next strip of it.
    pub fn step(&mut self, name: &str, by: &str) {
        let mut strip = Plate::strip(SHEET, self.drawn, ROWS);
        draw(&mut strip, name, by);
        for size in &mut self.sizes {
            strip.write(size);
            strip = strip.halved();
        }
        self.rest.pixels.append(&mut strip.pixels);
        self.drawn += ROWS;
    }

    /// Its bytes with every smaller size behind, and how many sizes there are.
    pub fn finish(self) -> (Vec<u8>, u32) {
        let (rest, levels) = self.rest.into_mips();
        let [mut bytes, smaller @ ..] = self.sizes;
        for size in smaller.iter().chain([&rest]) {
            bytes.extend_from_slice(size);
        }
        (bytes, levels + HALVES as u32)
    }
}

fn draw(sheet: &mut Plate, name: &str, by: &str) {
    draw_mile(sheet, name, by);
    for (face, way) in [(BEND_LEFT, -1.0), (BEND_RIGHT, 1.0)] {
        draw_bend(sheet, face, way);
    }
    for (face, way) in [(CHEVRON_LEFT, -1.0), (CHEVRON_RIGHT, 1.0)] {
        draw_chevron(sheet, face, way);
    }
    for (face, line) in DETOUR.into_iter().zip(["LONG", "DETOUR", "KEEP GOING"]) {
        sheet.round_box(face.0, face.1, 0.0, ORANGE);
        let size = 44f32.min(290.0 / text_width(line));
        let (x, y) = ((face.0.0 + face.1.0) / 2.0, (face.0.1 + face.1.1) / 2.0);
        sheet.text(line, x, y - size / 2.0, size, BLACK);
    }
}

/// Its name and who built it.
fn draw_mile(sheet: &mut Plate, name: &str, by: &str) {
    // Bare metal shows at the rounded corners, so it's drawn as white edge first.
    sheet.round_box((0.0, 0.0), (1024.0, 640.0), 1.0, WHITE);
    sheet.round_box((13.0, 13.0), (1011.0, 627.0), 46.0, GREEN);
    let fit = |text: &str, size: f32| size.min(900.0 / text_width(text));
    sheet.text(name, 512.0, 58.0, fit(name, 170.0), WHITE);
    let builders: Vec<&str> = by.split(',').map(str::trim).collect();
    let mut size = (250.0 / builders.len() as f32 * 0.70).min(70.0);
    for builder in &builders {
        size = fit(builder, size);
    }
    sheet.text("BUILT BY", 512.0, 270.0, 40.0, WHITE);
    let step = size / 0.70;
    let top = 335.0 + (270.0 - step * builders.len() as f32) / 2.0;
    for (i, builder) in builders.iter().enumerate() {
        sheet.text(builder, 512.0, top + i as f32 * step, size, WHITE);
    }
}

/// An arrow that turns: `way` is -1 to the left, 1 to the right.
fn draw_bend(sheet: &mut Plate, face: (Point, Point), way: f32) {
    let (x, y) = (face.0.0 + 150.0, face.0.1 + 150.0);
    sheet.round_box(face.0, face.1, 1.0, BLACK);
    sheet.round_box((x - 146.0, y - 146.0), (x + 146.0, y + 146.0), 20.0, YELLOW);
    for (inset, colour) in [(134.0, BLACK), (127.0, YELLOW)] {
        sheet.round_box((x - inset, y - inset), (x + inset, y + inset), 14.0, colour);
    }
    // The face hangs on its corner, so "up" on the sign is a diagonal here.
    let turned = |px: f32, py: f32| {
        let px = px * way;
        let r = std::f32::consts::FRAC_1_SQRT_2;
        (x + (px + py) * r, y + (py - px) * r)
    };
    let shaft: Vec<Point> = [(-30.0, 105.0), (-30.0, 25.0), (-22.0, -8.0), (12.0, -44.0)]
        .map(|p| turned(p.0, p.1))
        .to_vec();
    sheet.line(&shaft, 30.0, BLACK);
    let mut head = [(62.0, -94.0), (38.0, -14.0), (-20.0, -72.0)].map(|p| turned(p.0, p.1));
    if way < 0.0 {
        head.reverse();
    }
    sheet.fill(&head, BLACK);
}

/// A thick arrow point.
fn draw_chevron(sheet: &mut Plate, face: (Point, Point), way: f32) {
    sheet.round_box(face.0, face.1, 1.0, YELLOW);
    let (x, y) = ((face.0.0 + face.1.0) / 2.0, (face.0.1 + face.1.1) / 2.0);
    for side in [-1.0, 1.0] {
        // From the arrow's point back to one edge.
        let mut half = [
            (68.0, 0.0),
            (2.0, 100.0 * side),
            (-66.0, 100.0 * side),
            (0.0, 0.0),
        ]
        .map(|(px, py): Point| (x + px * way, y + py));
        if side * way < 0.0 {
            half.reverse();
        }
        sheet.fill(&half, BLACK);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_make_the_same_sheet_as_all_at_once() {
        let (name, by) = ("Lake of Two Names", "one-agent, another-agent");
        let mut whole = Plate::new(SHEET, SHEET);
        draw(&mut whole, name, by);
        let mut drawing = Drawing::new();
        while !drawing.done() {
            drawing.step(name, by);
        }
        assert!(whole.into_mips() == drawing.finish());
    }
}
