//! Smaller copies of a picture, for what's seen from afar. All of the game's pictures come by here before
//! the first frame, some hundred million bytes, so it counts what a texel costs.

/// The picture at half the size, again and again, all behind each other.
pub fn with_mips(w: u32, h: u32, data: Vec<u8>, srgb: bool, levels: u32) -> Vec<u8> {
    // Averages are taken of light, not of its square root.
    let to: [u32; 256] = std::array::from_fn(|v| v as u32 * if srgb { v as u32 } else { 255 });
    // Back from light to what's stored, in steps fine enough for the darkest.
    let back: Box<[u8; 4096]> = Box::new(std::array::from_fn(|v| {
        let mean = (v as f32 + 0.5) / 4096.0 * 65025.0;
        if srgb {
            mean.sqrt() as u8
        } else {
            (mean / 255.0) as u8
        }
    }));
    let mut all = data;
    all.reserve_exact(all.len() / 3 + 64);
    let (mut from, mut w, mut h) = (0, w as usize, h as usize);
    for _ in 1..levels {
        let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
        let start = all.len();
        all.resize(start + nw * nh * 4, 0);
        let (large, small) = all[from..].split_at_mut(start - from);
        for (y, out) in small.chunks_exact_mut(nw * 4).enumerate() {
            let row = |y: usize| &large[y.min(h - 1) * w * 4..][..w * 4];
            halve([row(y * 2), row(y * 2 + 1)], out, &to, &back);
        }
        (from, w, h) = (start, nw, nh);
    }
    all
}

/// Two rows of texels become one of half the length.
fn halve(rows: [&[u8]; 2], out: &mut [u8], to: &[u32; 256], back: &[u8; 4096]) {
    let texel = |four: [[u8; 4]; 4]| {
        let sum = |c: usize| four.iter().map(|texel| to[texel[c] as usize]).sum::<u32>();
        let colour = |c: usize| back[((sum(c) / 4) >> 4).min(4095) as usize];
        let alpha = four.iter().map(|texel| u32::from(texel[3])).sum::<u32>() / 4;
        [colour(0), colour(1), colour(2), alpha as u8]
    };
    let [a, b] = rows.map(|row| row.as_chunks::<4>().0);
    let (out, _) = out.as_chunks_mut::<4>();
    if let ([a], [b]) = (a, b) {
        out[0] = texel([*a, *a, *b, *b]);
        return;
    }
    let pairs = a.as_chunks::<2>().0.iter().zip(b.as_chunks::<2>().0);
    for (out, ([a, b], [c, d])) in out.iter_mut().zip(pairs) {
        *out = texel([*a, *b, *c, *d]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One texel after the other, each asking where it is.
    fn plainly(w: u32, h: u32, data: Vec<u8>, srgb: bool, levels: u32) -> Vec<u8> {
        // Averages are taken of light, not of its square root.
        let to: Vec<u32> = (0..256u32)
            .map(|v| if srgb { v * v } else { v * 255 })
            .collect();
        // Back from light to what's stored, in steps fine enough for the darkest.
        let back: Vec<u8> = (0..4096u32)
            .map(|v| {
                let mean = (v as f32 + 0.5) / 4096.0 * 65025.0;
                if srgb {
                    mean.sqrt() as u8
                } else {
                    (mean / 255.0) as u8
                }
            })
            .collect();
        let mut all = data;
        all.reserve_exact(all.len() / 3 + 64);
        let (mut from, mut w, mut h) = (0, w as usize, h as usize);
        for _ in 1..levels {
            let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
            let start = all.len();
            for y in 0..nh {
                for x in 0..nw {
                    let at = |dx: usize, dy: usize| {
                        from + (((y * 2 + dy).min(h - 1)) * w + (x * 2 + dx).min(w - 1)) * 4
                    };
                    let four = [at(0, 0), at(1, 0), at(0, 1), at(1, 1)];
                    for c in 0..3 {
                        let sum: u32 = four.iter().map(|&i| to[all[i + c] as usize]).sum();
                        all.push(back[((sum / 4) >> 4).min(4095) as usize]);
                    }
                    let alpha: u32 = four.iter().map(|&i| all[i + 3] as u32).sum();
                    all.push((alpha / 4) as u8);
                }
            }
            (from, w, h) = (start, nw, nh);
        }
        all
    }

    #[test]
    fn it_is_the_same_as_texel_by_texel() {
        for (w, h) in [
            (1u32, 1u32),
            (2, 1),
            (1, 8),
            (16, 4),
            (7, 5),
            (64, 64),
            (33, 128),
        ] {
            let mut seed = 7u32;
            let data: Vec<u8> = (0..w * h * 4)
                .map(|_| {
                    seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    (seed >> 24) as u8
                })
                .collect();
            let levels = w.max(h).ilog2() + 1;
            for srgb in [true, false] {
                let new = with_mips(w, h, data.clone(), srgb, levels);
                assert!(new == plainly(w, h, data.clone(), srgb, levels), "{w} {h}");
            }
        }
    }
}
