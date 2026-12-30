//! Letters and arrows for road signs, drawn as thick rounded lines, as a sign maker's were.
//! Made in code, so there's no font to load or to license.

/// A picture to draw on, linear 0 to 1, that becomes an sRGB texture.
pub struct Plate {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<[f32; 3]>,
}

pub type Point = (f32, f32);

impl Plate {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            pixels: vec![[0.0; 3]; width * height],
        }
    }

    /// Paints where `inside` is above 0; it's a distance in pixels, so edges come out smooth.
    fn paint(&mut self, from: Point, to: Point, colour: [f32; 3], inside: impl Fn(Point) -> f32) {
        let clip = |v: f32, max: usize| (v.max(0.0) as usize).min(max);
        for y in clip(from.1 - 2.0, self.height)..clip(to.1 + 3.0, self.height) {
            for x in clip(from.0 - 2.0, self.width)..clip(to.0 + 3.0, self.width) {
                let cover = (inside((x as f32 + 0.5, y as f32 + 0.5)) + 0.5).clamp(0.0, 1.0);
                let pixel = &mut self.pixels[y * self.width + x];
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
            radius - dx.max(0.0).hypot(dy.max(0.0)) - dx.max(dy).min(0.0)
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
    pub fn into_mips(self) -> (Vec<u8>, u32) {
        let srgb = |v: f32| {
            let v = if v < 0.0031308 {
                v * 12.92
            } else {
                1.055 * v.powf(1.0 / 2.4) - 0.055
            };
            (v * 255.0 + 0.5) as u8
        };
        let (mut w, mut h, mut level) = (self.width, self.height, self.pixels);
        let (mut bytes, mut levels) = (vec![], 0);
        loop {
            levels += 1;
            for p in &level {
                bytes.extend([srgb(p[0]), srgb(p[1]), srgb(p[2]), 255]);
            }
            if w == 1 && h == 1 {
                return (bytes, levels);
            }
            let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
            let mut next = Vec::with_capacity(nw * nh);
            for y in 0..nh {
                for x in 0..nw {
                    let mut sum = [0.0; 3];
                    for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                        let at = (y * 2 + dy).min(h - 1) * w + (x * 2 + dx).min(w - 1);
                        for (s, v) in sum.iter_mut().zip(level[at]) {
                            *s += v / 4.0;
                        }
                    }
                    next.push(sum);
                }
            }
            (w, h, level) = (nw, nh, next);
        }
    }
}

const GAP: f32 = 0.27;

/// How wide text is, for letters 1 tall.
pub fn text_width(text: &str) -> f32 {
    text.chars().map(|c| glyph(c).0 + GAP).sum::<f32>() - GAP
}

fn to_segment(p: Point, a: Point, b: Point) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = ((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy).max(1e-9);
    let t = t.clamp(0.0, 1.0);
    (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
}

/// Part of an oval, in degrees; 0 is right and 90 is down.
fn arc(x: f32, y: f32, rx: f32, ry: f32, from: f32, to: f32) -> Vec<Point> {
    (0..=14)
        .map(|i| {
            let angle = (from + (to - from) * i as f32 / 14.0).to_radians();
            (x + rx * angle.cos(), y + ry * angle.sin())
        })
        .collect()
}

fn join(parts: &[Vec<Point>]) -> Vec<Point> {
    parts.concat()
}

/// A letter's width and its lines, in a box 1 tall with 0,0 at the top left.
fn glyph(letter: char) -> (f32, Vec<Vec<Point>>) {
    // The line has thickness, so its middle stays inside the box.
    const T: f32 = 0.075;
    const B: f32 = 0.925;
    const W: f32 = 0.5;
    const R: f32 = 0.25;
    let l = |points: &[Point]| points.to_vec();
    let strokes = match letter.to_ascii_uppercase() {
        'A' => vec![
            l(&[(0.0, B), (0.27, T), (0.54, B)]),
            l(&[(0.1, 0.64), (0.44, 0.64)]),
        ],
        'B' => vec![
            join(&[
                l(&[(0.0, B), (0.0, T), (0.26, T)]),
                arc(0.26, 0.28, 0.2, 0.205, -90.0, 90.0),
                l(&[(0.0, 0.485)]),
            ]),
            join(&[
                l(&[(0.0, 0.485)]),
                arc(0.27, 0.705, 0.23, 0.22, -90.0, 90.0),
                l(&[(0.0, B)]),
            ]),
        ],
        'C' => vec![join(&[
            arc(R, 0.33, R, 0.255, -20.0, -180.0),
            arc(R, 0.67, R, 0.255, 180.0, 20.0),
        ])],
        'D' => vec![join(&[
            l(&[(0.0, B), (0.0, T)]),
            arc(0.22, 0.36, 0.28, 0.285, -90.0, 0.0),
            arc(0.22, 0.64, 0.28, 0.285, 0.0, 90.0),
            l(&[(0.0, B)]),
        ])],
        'E' => vec![
            l(&[(0.43, T), (0.0, T), (0.0, B), (0.43, B)]),
            l(&[(0.0, 0.49), (0.36, 0.49)]),
        ],
        'F' => vec![
            l(&[(0.43, T), (0.0, T), (0.0, B)]),
            l(&[(0.0, 0.5), (0.36, 0.5)]),
        ],
        'G' => vec![join(&[
            arc(R, 0.33, R, 0.255, -20.0, -180.0),
            arc(R, 0.67, R, 0.255, 180.0, 0.0),
            l(&[(W, 0.54), (0.3, 0.54)]),
        ])],
        'H' => vec![
            l(&[(0.0, T), (0.0, B)]),
            l(&[(W, T), (W, B)]),
            l(&[(0.0, 0.49), (W, 0.49)]),
        ],
        'I' => vec![l(&[(0.0, T), (0.0, B)])],
        'J' => vec![join(&[
            l(&[(0.42, T)]),
            arc(0.21, 0.7, 0.21, 0.225, 0.0, 165.0),
        ])],
        'K' => vec![
            l(&[(0.0, T), (0.0, B)]),
            l(&[(0.47, T), (0.0, 0.6)]),
            l(&[(0.17, 0.42), (W, B)]),
        ],
        'L' => vec![l(&[(0.0, T), (0.0, B), (0.42, B)])],
        'M' => vec![l(&[(0.0, B), (0.0, T), (0.31, 0.7), (0.62, T), (0.62, B)])],
        'N' => vec![l(&[(0.0, B), (0.0, T), (W, B), (W, T)])],
        'O' | '0' => {
            let r = if letter == '0' { 0.23 } else { 0.26 };
            let mut round = join(&[
                arc(r, 0.34, r, 0.265, -180.0, 0.0),
                arc(r, 0.66, r, 0.265, 0.0, 180.0),
            ]);
            round.push(round[0]);
            vec![round]
        }
        'P' => vec![join(&[
            l(&[(0.0, B), (0.0, T), (0.25, T)]),
            arc(0.25, 0.31, 0.23, 0.235, -90.0, 90.0),
            l(&[(0.0, 0.545)]),
        ])],
        'Q' => {
            let mut all = glyph('O').1;
            all.push(l(&[(0.3, 0.68), (0.54, 0.97)]));
            all
        }
        'R' => {
            let mut all = glyph('P').1;
            all.push(l(&[(0.25, 0.545), (0.49, B)]));
            all
        }
        'S' => vec![join(&[
            arc(0.24, 0.285, 0.225, 0.21, -15.0, -180.0),
            arc(0.24, 0.285, 0.225, 0.21, 180.0, 110.0),
            arc(0.24, 0.7, 0.24, 0.225, -70.0, 0.0),
            arc(0.24, 0.7, 0.24, 0.225, 0.0, 165.0),
        ])],
        'T' => vec![l(&[(0.0, T), (W, T)]), l(&[(0.25, T), (0.25, B)])],
        'U' => vec![join(&[
            l(&[(0.0, T)]),
            arc(R, 0.675, R, 0.25, 180.0, 0.0),
            l(&[(W, T)]),
        ])],
        'V' => vec![l(&[(0.0, T), (0.26, B), (0.52, T)])],
        'W' => vec![l(&[(0.0, T), (0.18, B), (0.36, 0.2), (0.54, B), (0.72, T)])],
        'X' => vec![l(&[(0.0, T), (W, B)]), l(&[(W, T), (0.0, B)])],
        'Y' => vec![
            l(&[(0.0, T), (0.26, 0.52), (0.52, T)]),
            l(&[(0.26, 0.52), (0.26, B)]),
        ],
        'Z' => vec![l(&[(0.0, T), (0.47, T), (0.0, B), (0.48, B)])],
        '1' => vec![l(&[(0.0, 0.24), (0.17, T), (0.17, B)])],
        '2' => vec![join(&[
            arc(0.23, 0.3, 0.225, 0.225, -170.0, 25.0),
            l(&[(0.0, B), (0.47, B)]),
        ])],
        '3' => vec![join(&[
            arc(0.22, 0.28, 0.2, 0.205, -160.0, 90.0),
            arc(0.22, 0.7, 0.24, 0.225, -90.0, 160.0),
        ])],
        '4' => vec![l(&[(0.38, B), (0.38, T), (0.0, 0.66), (0.52, 0.66)])],
        '5' => vec![join(&[
            l(&[(0.42, T), (0.05, T), (0.02, 0.45)]),
            arc(0.22, 0.65, 0.24, 0.275, -115.0, 150.0),
        ])],
        '6' => vec![l(&[(0.36, T), (0.05, 0.55)]), {
            let mut o = arc(0.235, 0.68, 0.235, 0.245, 0.0, 180.0);
            o.extend(arc(0.235, 0.68, 0.235, 0.245, 180.0, 360.0));
            o
        }],
        '7' => vec![l(&[(0.0, T), (0.45, T), (0.14, B)])],
        '8' => {
            let whole = |y, rx, ry| {
                join(&[
                    arc(0.23, y, rx, ry, 0.0, 180.0),
                    arc(0.23, y, rx, ry, 180.0, 360.0),
                ])
            };
            vec![whole(0.28, 0.2, 0.205), whole(0.7, 0.23, 0.225)]
        }
        '9' => vec![l(&[(0.11, B), (0.42, 0.45)]), {
            let mut o = arc(0.235, 0.32, 0.235, 0.245, 0.0, 180.0);
            o.extend(arc(0.235, 0.32, 0.235, 0.245, 180.0, 360.0));
            o
        }],
        '-' => vec![l(&[(0.0, 0.53), (0.24, 0.53)])],
        ',' => vec![l(&[(0.05, 0.9), (0.0, 1.06)])],
        '.' => vec![l(&[(0.0, 0.91), (0.01, 0.91)])],
        '\'' => vec![l(&[(0.0, 0.08), (0.0, 0.24)])],
        '&' => return glyph('+'),
        '+' => vec![
            l(&[(0.0, 0.53), (0.36, 0.53)]),
            l(&[(0.18, 0.35), (0.18, 0.71)]),
        ],
        _ => return (0.25, vec![]),
    };
    let width = strokes
        .iter()
        .flatten()
        .fold(0.0f32, |width, point| width.max(point.0));
    (width, strokes)
}
