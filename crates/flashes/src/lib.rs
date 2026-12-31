//! Does a run of pictures flash in a way that can give somebody a seizure?
//!
//! As in WCAG 2 and the rules for television: a flash is the light going up and down again (or down
//! and up) by a tenth of white or more, where the darker of the two is below 0.8. What counts is
//! how many there are within a second, and over how much of the picture at once.
//!
//! WCAG allows three in a second. Here three are already too many: our first lightning flashed three
//! times over half the picture in a quarter of a second, in the dark, and that must not come back.

use std::collections::VecDeque;

/// This many flashes in a second, over this much of the picture, are too many.
pub const TOO_MANY: usize = 3;
pub const TOO_MUCH: f32 = 0.25;

/// A change of light smaller than this is none, with 1 for white.
const CHANGE: f32 = 0.1;
/// Between two lights both brighter than this, nothing flashes.
const BRIGHT: f32 = 0.8;

/// The picture is looked at in this many squares, across and down. Single pixels change all the time
/// when a car drives past things.
pub const ACROSS: usize = 12;
pub const DOWN: usize = 9;

/// One square of the picture.
#[derive(Clone, Default)]
struct Square {
    /// The darkest and the brightest since the light last turned.
    low: f32,
    high: f32,
    /// Whether it was getting brighter when it last turned.
    rising: Option<bool>,
    /// When it turned, for a second.
    turns: VecDeque<f32>,
}

impl Square {
    fn new(light: f32) -> Self {
        Self {
            low: light,
            high: light,
            ..Self::default()
        }
    }

    fn see(&mut self, time: f32, light: f32) {
        self.low = self.low.min(light);
        self.high = self.high.max(light);
        let up = light - self.low >= CHANGE && self.low < BRIGHT;
        let down = self.high - light >= CHANGE && light < BRIGHT;
        if up && self.rising != Some(true) {
            self.turn(time, true);
            self.high = light;
        } else if down && self.rising != Some(false) {
            self.turn(time, false);
            self.low = light;
        }
        while self.turns.front().is_some_and(|t| time - t > 1.0) {
            self.turns.pop_front();
        }
    }

    fn turn(&mut self, time: f32, rising: bool) {
        self.rising = Some(rising);
        self.turns.push_back(time);
    }

    /// There and back is one.
    fn flashes(&self) -> usize {
        self.turns.len() / 2
    }
}

/// The worst second so far.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Worst {
    /// Flashes in that second, over `TOO_MUCH` of the picture or more.
    pub flashes: usize,
    /// When it ended, in seconds.
    pub at: f32,
    /// How much of the picture had so many, 0 to 1.
    pub share: f32,
}

impl Worst {
    pub fn too_many(&self) -> bool {
        self.flashes >= TOO_MANY
    }
}

/// Looks at one picture after another.
#[derive(Clone, Default)]
pub struct Watch {
    squares: Vec<Square>,
    worst: Worst,
}

impl Watch {
    /// The next picture: how light each square is, 0 to 1, always as many (see `squares`).
    pub fn see(&mut self, time: f32, lights: &[f32]) {
        if self.squares.is_empty() {
            self.squares = lights.iter().map(|&light| Square::new(light)).collect();
        }
        assert_eq!(self.squares.len(), lights.len(), "another size of picture");
        for (square, &light) in self.squares.iter_mut().zip(lights) {
            square.see(time, light);
        }
        let share = |flashes: usize| {
            let many = self.squares.iter().filter(|s| s.flashes() >= flashes);
            many.count() as f32 / self.squares.len() as f32
        };
        let mut now = Worst::default();
        for flashes in (1..).take_while(|&flashes| share(flashes) >= TOO_MUCH) {
            now = Worst {
                flashes,
                at: time,
                share: share(flashes),
            };
        }
        if (now.flashes, now.share) > (self.worst.flashes, self.worst.share) {
            self.worst = now;
        }
    }

    pub fn worst(&self) -> Worst {
        self.worst
    }
}

/// How light each square of a picture is, 0 to 1, from its pixels: red, green, blue and alpha, a
/// byte each, as a screen gets them.
pub fn squares(width: usize, pixels: &[u8]) -> Vec<f32> {
    let height = pixels.len() / 4 / width;
    let mut sums = vec![(0.0f32, 0u32); ACROSS * DOWN];
    for (i, pixel) in pixels.as_chunks::<4>().0.iter().enumerate() {
        let (x, y) = (i % width, i / width);
        let square = &mut sums[y * DOWN / height * ACROSS + x * ACROSS / width];
        let [r, g, b] = [pixel[0], pixel[1], pixel[2]].map(linear);
        square.0 += 0.2126 * r + 0.7152 * g + 0.0722 * b;
        square.1 += 1;
    }
    sums.iter()
        .map(|(sum, n)| sum / *n.max(&1) as f32)
        .collect()
}

fn linear(byte: u8) -> f32 {
    let c = f32::from(byte) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}
