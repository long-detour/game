//! Pictures as graphics cards like to have them: BC7, a quarter of the size, which the card reads as it is.
//! So there's less to hand over at the start, less memory in use, and less to read for every picture drawn,
//! which is what a weaker computer is short of. Each four by four texels lie on a line between two colours.
//! Of BC7's eight ways to write that down two are used. The sixth is the quickest to find, and the best
//! where colours change softly. With the fifth, alpha goes its own way: our grounds keep in it how high
//! each grain lies, which has little to do with its colour.

mod apart;

/// How far along the line each of the sixteen steps is, of 64.
const STEPS: [i32; 16] = [0, 4, 9, 13, 17, 21, 26, 30, 34, 38, 43, 47, 51, 55, 60, 64];

type Texel = [f32; 4];
type Block = [Texel; 16];

/// How many bytes a picture has with so many sizes of it.
pub fn size_of(w: u32, h: u32, levels: u32, squeezed: bool) -> usize {
    let size = |level: u32| {
        let (w, h) = ((w >> level).max(1), (h >> level).max(1));
        (if squeezed {
            w.div_ceil(4) * h.div_ceil(4) * 16
        } else {
            w * h * 4
        }) as usize
    };
    (0..levels).map(size).sum()
}

/// A picture with its smaller copies behind it, as `with_mips` makes them, and the same squeezed.
pub fn squeeze(w: u32, h: u32, levels: u32, data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len() / 4 + 64);
    let (mut w, mut h, mut from) = (w as usize, h as usize, 0);
    for _ in 0..levels {
        let (texels, _) = data[from..from + w * h * 4].as_chunks::<4>();
        for y in (0..h).step_by(4) {
            for x in (0..w).step_by(4) {
                // At the edge of the smallest the last texel stands for those that aren't there.
                let block = std::array::from_fn(|i| {
                    let at = (y + i / 4).min(h - 1) * w + (x + i % 4).min(w - 1);
                    texels[at].map(f32::from)
                });
                out.extend(best(&block).to_le_bytes());
            }
        }
        from += w * h * 4;
        (w, h) = ((w / 2).max(1), (h / 2).max(1));
    }
    out
}

/// An end of the line as it's stored: seven bits each, and one that all four share.
#[derive(Clone, Copy)]
struct End {
    parts: [u8; 4],
    shared: u8,
}

impl End {
    fn near(wanted: Texel, opaque: bool) -> Self {
        let with = |shared: u8| {
            let parts =
                wanted.map(|v| ((v - f32::from(shared)) * 0.5 + 0.5).clamp(0.0, 127.0) as u8);
            let end = Self { parts, shared };
            let off = less(end.texel(), wanted);
            (end, dot(off, off))
        };
        let (odd, even) = (with(1), with(0));
        // Only with the shared bit is 255 possible, and what's solid has to stay so.
        if opaque || odd.1 <= even.1 {
            odd.0
        } else {
            even.0
        }
    }

    fn texel(self) -> Texel {
        self.parts.map(|v| f32::from(v << 1 | self.shared))
    }
}

/// One block, and as near as it gets.
fn best(block: &Block) -> u128 {
    let (together, missed) = together(block);
    // Nobody sees less than this, and most blocks have no alpha of their own.
    if missed < 16.0 * 4.0 || block.iter().all(|texel| texel[3] == block[0][3]) {
        return together;
    }
    let (apart, misses) = apart::squeezed(block);
    if misses < missed { apart } else { together }
}

/// All four on one line, and how far off that is.
fn together(block: &Block) -> (u128, f32) {
    let opaque = block.iter().all(|texel| texel[3] == 255.0);
    let (from, to) = line(block);
    let ends = [from, to].map(|end| End::near(end, opaque));
    let steps = nearest(block, ends);
    // With the steps known, the best line through them is one sum away.
    let better = fitted(block, &steps, &STEPS.map(|step| step as f32 * (1.0 / 64.0)))
        .map(|end| End::near(end, opaque));
    let closer = nearest(block, better);
    let (first, second) = (off(block, ends, &steps), off(block, better, &closer));
    if second < first {
        (written(better, closer), second)
    } else {
        (written(ends, steps), first)
    }
}

fn dot(a: Texel, b: Texel) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3]
}

fn less(a: Texel, b: Texel) -> Texel {
    std::array::from_fn(|c| a[c] - b[c])
}

/// The ends of the line along which the texels differ most.
fn line(block: &Block) -> (Texel, Texel) {
    let mut mean = [0.0; 4];
    for texel in block {
        for c in 0..4 {
            mean[c] += texel[c] * (1.0 / 16.0);
        }
    }
    let mut spread = [[0.0; 4]; 4];
    for texel in block {
        let d = less(*texel, mean);
        for (row, a) in spread.iter_mut().zip(d) {
            for (sum, b) in row.iter_mut().zip(d) {
                *sum += a * b;
            }
        }
    }
    let widest = (0..4)
        .max_by(|&a, &b| spread[a][a].total_cmp(&spread[b][b]))
        .unwrap_or(0);
    let mut way = spread[widest];
    for _ in 0..4 {
        let most = way.iter().fold(1e-6_f32, |m, v| m.max(v.abs()));
        let unit = way.map(|v| v / most);
        way = spread.map(|row| dot(row, unit));
    }
    let length = dot(way, way).sqrt();
    if length < 1e-3 {
        return (mean, mean);
    }
    let way = way.map(|v| v / length);
    let (mut low, mut high) = (f32::MAX, f32::MIN);
    for texel in block {
        let along = dot(less(*texel, mean), way);
        (low, high) = (low.min(along), high.max(along));
    }
    let at = |along: f32| std::array::from_fn(|c| mean[c] + way[c] * along);
    (at(low), at(high))
}

/// For each texel the step that's closest to it.
fn nearest(block: &Block, ends: [End; 2]) -> [u8; 16] {
    let [from, to] = ends.map(End::texel);
    let way = less(to, from);
    let scale = 15.0 / dot(way, way).max(1e-6);
    block.map(|texel| (dot(less(texel, from), way) * scale + 0.5).clamp(0.0, 15.0) as u8)
}

/// The line that fits best when each texel stays on its step: least squares.
fn fitted(block: &Block, steps: &[u8; 16], along: &[f32]) -> [Texel; 2] {
    let (mut aa, mut ab, mut bb) = (0.0, 0.0, 0.0);
    let (mut a, mut b) = ([0.0; 4], [0.0; 4]);
    for (texel, &step) in block.iter().zip(steps) {
        let t = along[step as usize];
        let s = 1.0 - t;
        aa += s * s;
        ab += s * t;
        bb += t * t;
        for c in 0..4 {
            a[c] += s * texel[c];
            b[c] += t * texel[c];
        }
    }
    let whole = aa * bb - ab * ab;
    if whole < 1e-4 {
        let mean = std::array::from_fn(|c| (a[c] + b[c]) * (1.0 / 16.0));
        return [mean, mean];
    }
    let one = 1.0 / whole;
    [
        std::array::from_fn(|c| (a[c] * bb - b[c] * ab) * one),
        std::array::from_fn(|c| (b[c] * aa - a[c] * ab) * one),
    ]
}

/// How far the block is from what would be drawn.
fn off(block: &Block, ends: [End; 2], steps: &[u8; 16]) -> f32 {
    let [from, to] = ends.map(End::texel);
    let way = less(to, from);
    let mut sum = 0.0;
    for (texel, &step) in block.iter().zip(steps) {
        let t = STEPS[step as usize] as f32 * (1.0 / 64.0);
        let d: Texel = std::array::from_fn(|c| from[c] + way[c] * t - texel[c]);
        sum += dot(d, d);
    }
    sum
}

fn written(mut ends: [End; 2], mut steps: [u8; 16]) -> u128 {
    // The first step has only three bits: if it needs the fourth, the line is turned round.
    if steps[0] > 7 {
        ends.swap(0, 1);
        steps = steps.map(|step| 15 - step);
    }
    let (mut bits, mut at) = (1u128 << 6, 7);
    let mut put = |value: u8, many: u32| {
        bits |= u128::from(value) << at;
        at += many;
    };
    for c in 0..4 {
        for end in ends {
            put(end.parts[c], 7);
        }
    }
    for end in ends {
        put(end.shared, 1);
    }
    for (i, step) in steps.into_iter().enumerate() {
        put(step, if i == 0 { 3 } else { 4 });
    }
    bits
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::with_mips;

    /// What the card makes of a block.
    fn drawn(bits: u128) -> [[u8; 4]; 16] {
        let get = |at: u32, many: u32| (bits >> at) as i32 & ((1 << many) - 1);
        if bits & 63 == 32 {
            return apart::drawn(get);
        }
        assert_eq!(bits & 127, 64, "the sixth way");
        let ends = [0, 1].map(|e: u32| {
            std::array::from_fn::<_, 4, _>(|c| {
                get(7 + c as u32 * 14 + e * 7, 7) << 1 | get(63 + e, 1)
            })
        });
        std::array::from_fn(|i| {
            let step = if i == 0 {
                get(65, 3)
            } else {
                get(64 + i as u32 * 4, 4)
            };
            let t = STEPS[step as usize];
            std::array::from_fn(|c| (((64 - t) * ends[0][c] + t * ends[1][c] + 32) >> 6) as u8)
        })
    }

    #[test]
    fn it_looks_the_same() {
        // Soft in all four, as most of a photograph is, and in no multiple of four at the end.
        let (w, h) = (64u32, 32u32);
        let data: Vec<u8> = (0..w * h)
            .flat_map(|i| {
                let (x, y) = (i % w, i / w);
                [x * 3, y * 7, 200 - x * 2, 255].map(|v| v as u8)
            })
            .collect();
        let whole = with_mips(w, h, data, true, 7);
        let blocks = squeeze(w, h, 7, &whole);
        assert_eq!(whole.len(), size_of(w, h, 7, false));
        assert_eq!(blocks.len(), size_of(w, h, 7, true));
        for (b, block) in blocks.as_chunks::<16>().0[..128].iter().enumerate() {
            let (x, y) = (b % 16 * 4, b / 16 * 4);
            for (i, seen) in drawn(u128::from_le_bytes(*block)).iter().enumerate() {
                let at = ((y + i / 4) * 64 + x + i % 4) * 4;
                for (a, b) in seen.iter().zip(&whole[at..at + 4]) {
                    assert!(a.abs_diff(*b) < 8, "{seen:?} {:?}", &whole[at..at + 4]);
                }
                assert_eq!(seen[3], 255, "solid stays solid");
            }
        }
    }

    #[test]
    fn alpha_may_go_its_own_way() {
        // Brighter to the right, and every other texel lies low.
        let block: Block = std::array::from_fn(|i| {
            let light = 60.0 + (i % 4) as f32 * 30.0;
            [
                light,
                light,
                light * 0.5,
                if i % 2 == i / 4 % 2 { 40.0 } else { 220.0 },
            ]
        });
        let bits = best(&block);
        assert_eq!(bits & 63, 32, "the fifth way");
        for (seen, real) in drawn(bits).iter().flatten().zip(block.iter().flatten()) {
            assert!((f32::from(*seen) - real).abs() < 4.0, "{seen} {real}");
        }
    }

    #[test]
    #[ignore = "looks at all pictures: cargo test --release -p unpack game -- --ignored --nocapture"]
    fn the_games_pictures() {
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../game/assets");
        let mut files: Vec<_> = std::fs::read_dir(folder)
            .unwrap()
            .flatten()
            .map(|f| f.path())
            .collect();
        for folder in files.clone().iter().filter(|f| f.is_dir()) {
            files.extend(
                std::fs::read_dir(folder)
                    .unwrap()
                    .flatten()
                    .map(|f| f.path()),
            );
        }
        files.retain(|f| f.extension().is_some_and(|e| e == "webp"));
        files.sort();
        for file in files {
            let began = std::time::Instant::now();
            let (w, h, pixels) = crate::unpack(&std::fs::read(&file).unwrap());
            let opened = began.elapsed().as_millis();
            let began = std::time::Instant::now();
            let blocks = squeeze(w, h, 1, &pixels);
            let took = began.elapsed().as_millis();
            let (texels, _) = pixels.as_chunks::<4>();
            let mut off = [0f64; 4];
            for (b, block) in blocks.as_chunks::<16>().0.iter().enumerate() {
                let (x, y) = (b % (w as usize / 4) * 4, b / (w as usize / 4) * 4);
                for (i, seen) in drawn(u128::from_le_bytes(*block)).iter().enumerate() {
                    let real = texels[(y + i / 4) * w as usize + x + i % 4];
                    for c in 0..4 {
                        off[c] += (f64::from(seen[c]) - f64::from(real[c])).powi(2);
                    }
                }
            }
            let db = |e: f64, n: f64| 10.0 * (65025.0 / (e / n).max(1e-9)).log10();
            let n = f64::from(w * h);
            let clear = texels.iter().any(|t| t[3] < 255);
            println!(
                "{:40} {w:4}x{h:<4} open {opened:4} ms, squeeze {took:4} ms, rgb {:.1} dB, alpha {:.1}{}",
                file.strip_prefix(env!("CARGO_MANIFEST_DIR"))
                    .unwrap()
                    .display()
                    .to_string()
                    .replace("../../game/assets/", ""),
                db(off[0] + off[1] + off[2], n * 3.0),
                db(off[3], n),
                if clear { " see-through" } else { "" }
            );
        }
    }
}
