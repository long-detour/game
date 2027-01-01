//! Letters and arrows for road signs, drawn as thick rounded lines, as a sign maker's were.
//! Made in code, so there's no font to load or to license.

mod glyphs;

pub use self::glyphs::glyph;

/// A picture to draw on, linear 0 to 1, that becomes an sRGB texture.
/// It can be a strip of a taller one: what's painted above and below it is left out.
pub struct Plate {
    pub width: usize,
    pub height: usize,
    /// Which row of the whole picture its first one is.
    top: usize,
    pub pixels: Vec<[f32; 3]>,
}

pub type Point = (f32, f32);

impl Plate {
    pub fn new(width: usize, height: usize) -> Self {
        Self::strip(width, 0, height)
    }

    /// The `height` rows from `top` down.
    pub fn strip(width: usize, top: usize, height: usize) -> Self {
        Self {
            width,
            height,
            top,
            pixels: vec![[0.0; 3]; width * height],
        }
    }

    /// Paints where `inside` is above 0; it's a distance in pixels, so edges come out smooth.
    fn paint(&mut self, from: Point, to: Point, colour: [f32; 3], inside: impl Fn(Point) -> f32) {
        let columns = clip(from.0 - 2.0, 0, self.width)..clip(to.0 + 3.0, 0, self.width);
        let (top, end) = (self.top, self.top + self.height);
        for y in clip(from.1 - 2.0, top, end)..clip(to.1 + 3.0, top, end) {
            for x in columns.clone() {
                let cover = (inside((x as f32 + 0.5, y as f32 + 0.5)) + 0.5).clamp(0.0, 1.0);
                let pixel = &mut self.pixels[(y - top) * self.width + x];
                for (old, new) in pixel.iter_mut().zip(colour) {
                    *old += (new - *old) * cover;
                }
            }
        }
    }

    pub fn round_box(&mut self, from: Point, to: Point, radius: f32, colour: [f32; 3]) {
        let middle = ((from.0 + to.0) / 2.0, (from.1 + to.1) / 2.0);
        let half = ((to.0 - from.0) / 2.0, (to.1 - from.1) / 2.0);
        self.paint(from, to, colour, |p| {
            let dx = (p.0 - middle.0).abs() - half.0 + radius;
            let dy = (p.1 - middle.1).abs() - half.1 + radius;
            radius - length(dx.max(0.0), dy.max(0.0)) - dx.max(dy).min(0.0)
        });
    }

    pub fn line(&mut self, points: &[Point], thick: f32, colour: [f32; 3]) {
        let edge = |pick: fn(&Point) -> f32| {
            let low = points.iter().map(pick).fold(f32::MAX, f32::min) - thick;
            (
                low,
                points.iter().map(pick).fold(f32::MIN, f32::max) + thick,
            )
        };
        let ((x0, x1), (y0, y1)) = (edge(|p| p.0), edge(|p| p.1));
        self.paint((x0, y0), (x1, y1), colour, |p| {
            let nearest = points
                .windows(2)
                .map(|w| to_segment(p, w[0], w[1]))
                .fold(f32::MAX, f32::min);
            thick / 2.0 - nearest
        });
    }

    /// A filled shape with straight sides, going round clockwise on screen, bulging outwards.
    pub fn fill(&mut self, points: &[Point], colour: [f32; 3]) {
        let edge = |pick: fn(&Point) -> f32| {
            let low = points.iter().map(pick).fold(f32::MAX, f32::min);
            (low, points.iter().map(pick).fold(f32::MIN, f32::max))
        };
        let ((x0, x1), (y0, y1)) = (edge(|p| p.0), edge(|p| p.1));
        self.paint((x0, y0), (x1, y1), colour, |p| {
            (0..points.len())
                .map(|i| {
                    let (a, b) = (points[i], points[(i + 1) % points.len()]);
                    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                    (dx * (p.1 - a.1) - dy * (p.0 - a.0)) / dx.hypot(dy)
                })
                .fold(f32::MAX, f32::min)
        });
    }

    /// Text with its middle at `x` and its top at `top`, `size` pixels tall.
    pub fn text(&mut self, text: &str, x: f32, top: f32, size: f32, colour: [f32; 3]) {
        let mut pen = x - text_width(text) * size / 2.0;
        for letter in text.chars() {
            let (width, strokes) = glyph(letter);
            for stroke in &strokes {
                let points: Vec<Point> = stroke
                    .iter()
                    .map(|p| (pen + p.0 * size, top + p.1 * size))
                    .collect();
                self.line(&points, size * 0.155, colour);
            }
            pen += (width + GAP) * size;
        }
    }

    /// RGBA bytes with every smaller size after it, so far signs don't flicker.
    pub fn into_mips(mut self) -> (Vec<u8>, u32) {
        let (mut bytes, mut levels) = (vec![], 1);
        self.write(&mut bytes);
        while self.width > 1 || self.height > 1 {
            self = self.halved();
            self.write(&mut bytes);
            levels += 1;
        }
        (bytes, levels)
    }

    /// Adds its pixels to `bytes`, as sRGB with full alpha.
    pub fn write(&self, bytes: &mut Vec<u8>) {
        // Most of a sign is one colour, and the curve is slow: only work out what changes.
        let (mut last, mut made) = ([-1.0; 3], [0; 4]);
        for &p in &self.pixels {
            if p != last {
                (last, made) = (p, [srgb(p[0]), srgb(p[1]), srgb(p[2]), 255]);
            }
            bytes.extend(made);
        }
    }

    /// The same at half the size.
    pub fn halved(&self) -> Self {
        let (w, h) = (self.width, self.height);
        let (width, height) = ((w / 2).max(1), (h / 2).max(1));
        let mut pixels = Vec::with_capacity(width * height);
        for y in 0..height {
            for x in 0..width {
                let mut sum = [0.0; 3];
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let at = (y * 2 + dy).min(h - 1) * w + (x * 2 + dx).min(w - 1);
                    for (s, v) in sum.iter_mut().zip(self.pixels[at]) {
                        *s += v / 4.0;
                    }
                }
                pixels.push(sum);
            }
        }
        Self {
            width,
            height,
            top: self.top / 2,
            pixels,
        }
    }
}

fn clip(v: f32, min: usize, max: usize) -> usize {
    (v.max(0.0) as usize).clamp(min, max)
}

fn srgb(v: f32) -> u8 {
    let v = if v < 0.0031308 {
        v * 12.92
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    };
    (v * 255.0 + 0.5) as u8
}

pub const GAP: f32 = 0.27;

/// How wide text is, for letters 1 tall.
pub fn text_width(text: &str) -> f32 {
    text.chars().map(|c| glyph(c).0 + GAP).sum::<f32>() - GAP
}

fn to_segment(p: Point, a: Point, b: Point) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = ((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy).max(1e-9);
    let t = t.clamp(0.0, 1.0);
    length(p.0 - a.0 - t * dx, p.1 - a.1 - t * dy)
}

/// `hypot` without its care for huge numbers, which costs several times as much.
fn length(x: f32, y: f32) -> f32 {
    (x * x + y * y).sqrt()
}
