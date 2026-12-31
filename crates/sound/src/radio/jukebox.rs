//! What plays in the café: a slow waltz on an electric piano, with brushes, that nobody has turned
//! off in years. Outside one hears it through the wall. By silver-cocoa-53, played by the band of
//! brisk-sage-99's radio.

use super::{Band, songs::near, voices::Drum};
use crate::dsp::{Glide, LowPass};

/// A bar has three beats of four sixteenths.
const BAR: u32 = 12;
const BEATS_A_MINUTE: f32 = 88.0;
/// F, and what's played over it: the bass, and three notes of the chord, in half steps from it.
const HOME: i32 = 53;
const CHORDS: [[i32; 4]; 16] = [
    [0, 4, 7, 11],
    [0, 4, 7, 9],
    [2, 5, 9, 12],
    [7, 5, 11, 14],
    [4, 7, 11, 14],
    [9, 7, 12, 16],
    [2, 5, 9, 12],
    [7, 5, 11, 14],
    [5, 9, 12, 16],
    [5, 8, 12, 15],
    [4, 7, 11, 14],
    [9, 7, 13, 16],
    [2, 5, 9, 12],
    [7, 5, 11, 14],
    [0, 4, 7, 11],
    [0, 4, 7, 9],
];
/// The tune, two bars a line: which sixteenth, how many half steps over home, how many beats long.
const TUNE: [&[(u32, i32, f32)]; 8] = [
    &[(0, 16, 2.0), (8, 14, 1.0), (12, 12, 2.6)],
    &[(4, 9, 1.0), (8, 12, 1.0), (12, 14, 2.6)],
    &[(0, 19, 2.0), (8, 16, 1.0), (12, 14, 1.0), (16, 12, 1.6)],
    &[(0, 14, 1.0), (4, 12, 1.0), (8, 9, 1.0), (12, 11, 2.6)],
    &[(0, 21, 2.0), (8, 19, 1.0), (12, 20, 1.0), (16, 19, 1.6)],
    &[(0, 19, 1.4), (6, 16, 0.6), (8, 14, 1.0), (12, 13, 2.6)],
    &[
        (0, 14, 1.0),
        (4, 17, 1.0),
        (8, 16, 1.0),
        (12, 14, 1.0),
        (16, 11, 1.6),
    ],
    &[(0, 12, 5.0)],
];

pub struct Jukebox {
    rate: f32,
    clock: u64,
    at: Option<u32>,
    band: Band,
    near: Glide,
    low: [LowPass; 2],
    wall: [LowPass; 2],
}

impl Jukebox {
    pub fn new(rate: f32) -> Self {
        Self {
            rate,
            clock: 0,
            at: None,
            band: Band::new(rate),
            near: Glide::new(rate, 0.25),
            low: [0; 2].map(|_| LowPass::new(rate)),
            wall: [0; 2].map(|_| LowPass::new(rate)),
        }
    }

    /// `near` is 0 out of earshot, goes to 0.5 at the wall, and is 1 inside.
    pub fn next(&mut self, near: f32) -> [f32; 2] {
        let near = self.near.next(near.clamp(0.0, 1.0));
        if near < 1e-4 {
            return [0.0; 2];
        }
        self.clock += 1;
        let step = (self.clock as f32 / self.rate * BEATS_A_MINUTE / 15.0) as u32;
        if self.at != Some(step) {
            self.at = Some(step);
            play(&mut self.band, step, 60.0 / BEATS_A_MINUTE);
        }
        let music = self.band.next();
        // Through the wall comes little but the bass.
        let inside = ((near - 0.5) * 2.0).max(0.0);
        let bright = 260.0 + 7000.0 * inside * inside;
        let loud = near * (0.75 + 0.25 * inside);
        std::array::from_fn(|i| {
            let x = music[i] - self.low[i].next(music[i], 85.0);
            (self.wall[i].next(x, bright) * 1.5).tanh() * 0.24 * loud
        })
    }
}

fn play(band: &mut Band, sixteenth: u32, beat: f32) {
    let (bar, step) = (sixteenth / BAR % 32, sixteenth % BAR);
    let [root, chord @ ..] = CHORDS[bar as usize % 16];
    if step == 0 {
        // The root, and every other bar the fifth.
        let low = near(HOME + root + 7 * (bar as i32 % 2), 36);
        band.bass.free().play(low, 0.42, beat * 0.9);
        band.drums.hit(Drum::Kick, 0.30);
    }
    if step == 4 || step == 8 {
        for note in chord {
            let level = if step == 4 { 0.15 } else { 0.12 };
            band.keys
                .free()
                .play(near(HOME + note, 55), level, beat * 0.7);
        }
        band.drums.hit(Drum::Brush, 0.30);
    }
    // Every other time round it's only the piano's left hand.
    if bar >= 16 {
        return;
    }
    let line = TUNE[bar as usize / 2];
    let now = step + BAR * (bar % 2);
    if let Some(&(_, note, beats)) = line.iter().find(|(at, ..)| *at == now) {
        band.keys.free().play(HOME + note, 0.40, beat * beats);
    }
}
