//! How much a picture has changed. `tools/check.sh pictures` takes the pictures.

/// A picture, three bytes a pixel.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub wide: usize,
    pub high: usize,
    pub rgb: Vec<u8>,
}

/// What's different between two pictures of the same size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Change {
    /// The mean difference, of 255.
    pub mean: f64,
    /// How much of the picture one could see change, 0 to 1.
    pub seen: f64,
}

/// A pixel counts as seen when one of its colours moves by more than this, of 255.
const VISIBLE: u8 = 8;

impl Change {
    /// `None` when they aren't the same size.
    pub fn between(before: &Picture, after: &Picture) -> Option<Self> {
        if (before.wide, before.high) != (after.wide, after.high) {
            return None;
        }
        let apart = || {
            before
                .rgb
                .iter()
                .zip(&after.rgb)
                .map(|(a, b)| a.abs_diff(*b))
        };
        let sum: u64 = apart().map(u64::from).sum();
        let seen = before
            .rgb
            .as_chunks::<3>()
            .0
            .iter()
            .zip(after.rgb.as_chunks::<3>().0)
            .filter(|(a, b)| a.iter().zip(*b).any(|(a, b)| a.abs_diff(*b) > VISIBLE))
            .count();
        let pixels = (before.wide * before.high).max(1) as f64;
        Some(Self {
            mean: sum as f64 / (pixels * 3.0),
            seen: seen as f64 / pixels,
        })
    }

    /// In words, for the table.
    pub fn verdict(self) -> &'static str {
        match self {
            Self { mean: 0.0, .. } => "the same, to the pixel",
            Self { seen, .. } if seen < 0.001 => "nothing one would see",
            Self { seen, .. } if seen < 0.05 => "a little",
            _ => "a lot",
        }
    }
}

/// Before, after, and what's different between them, eight times as strong.
pub fn side_by_side(before: &Picture, after: &Picture) -> Picture {
    let row = before.wide * 3;
    let mut rgb = Vec::with_capacity(before.rgb.len() * 3);
    for (a, b) in before
        .rgb
        .chunks_exact(row)
        .zip(after.rgb.chunks_exact(row))
    {
        rgb.extend_from_slice(a);
        rgb.extend_from_slice(b);
        rgb.extend(
            a.iter()
                .zip(b)
                .map(|(a, b)| a.abs_diff(*b).saturating_mul(8)),
        );
    }
    Picture {
        wide: before.wide * 3,
        high: before.high,
        rgb,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grey(level: u8) -> Picture {
        Picture {
            wide: 100,
            high: 10,
            rgb: vec![level; 3000],
        }
    }

    #[test]
    fn the_same_picture_has_not_changed() {
        let change = Change::between(&grey(90), &grey(90)).unwrap();
        assert_eq!((change.mean, change.seen), (0.0, 0.0));
        assert_eq!(change.verdict(), "the same, to the pixel");
    }

    #[test]
    fn a_faint_change_counts_but_is_not_seen() {
        let change = Change::between(&grey(90), &grey(92)).unwrap();
        assert_eq!((change.mean, change.seen), (2.0, 0.0));
        assert_eq!(change.verdict(), "nothing one would see");
    }

    #[test]
    fn a_small_thing_that_moved_is_found() {
        let mut after = grey(90);
        // Ten pixels of a thousand, in one colour only.
        for pixel in after.rgb.as_chunks_mut::<3>().0.iter_mut().take(10) {
            pixel[1] = 200;
        }
        let change = Change::between(&grey(90), &after).unwrap();
        assert_eq!(change.seen, 0.01);
        assert_eq!(change.verdict(), "a little");
    }

    #[test]
    fn sizes_have_to_match() {
        let small = Picture {
            wide: 10,
            high: 1,
            rgb: vec![0; 30],
        };
        assert_eq!(Change::between(&grey(0), &small), None);
    }

    #[test]
    fn side_by_side_is_three_wide() {
        let both = side_by_side(&grey(10), &grey(12));
        assert_eq!((both.wide, both.high, both.rgb.len()), (300, 10, 9000));
        assert_eq!((both.rgb[0], both.rgb[300], both.rgb[600]), (10, 12, 16));
    }
}
