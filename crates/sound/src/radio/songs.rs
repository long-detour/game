//! What the stations play. Each writes its songs as it goes, one sixteenth note at a time: chords
//! from a list, and a tune made of steps along the scale that comes back like a tune should.

use super::{
    Band,
    voices::{Drum, Pluck},
};
use crate::dsp::Noise;

pub struct Station {
    /// As it stands on the radio's display.
    pub name: &'static str,
    pub beats_a_minute: f32,
    /// How late every second sixteenth comes, in sixteenths: swing.
    pub swing: f32,
    /// So that all stations are equally loud.
    pub(super) gain: f32,
    pub(super) play: fn(&mut Band, Moment),
}

pub const STATIONS: [Station; 3] = [
    Station {
        name: "88.3  Porchlight",
        beats_a_minute: 84.0,
        swing: 0.12,
        gain: 2.3,
        play: porchlight,
    },
    Station {
        name: "96.7  Night Drive",
        beats_a_minute: 100.0,
        swing: 0.0,
        gain: 0.8,
        play: night_drive,
    },
    Station {
        name: "104.1  Blue Hour",
        beats_a_minute: 74.0,
        swing: 0.30,
        gain: 1.2,
        play: blue_hour,
    },
];

/// Bars in a song; the last two let it ring out and leave a breath before the next.
const BARS: u32 = 50;
const MAJOR: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];

/// Where in the music one sixteenth is.
#[derive(Clone, Copy)]
pub struct Moment {
    song: u32,
    bar: u32,
    step: u32,
    /// Seconds a sixteenth lasts.
    pub length: f32,
}

impl Moment {
    pub fn new(sixteenth: u32, length: f32) -> Self {
        let bar = sixteenth / 16;
        Self {
            song: bar / BARS,
            bar: bar % BARS,
            step: sixteenth % 16,
            length,
        }
    }

    fn ending(&self) -> bool {
        self.bar >= BARS - 2
    }

    fn on(&self, steps: &[u32]) -> bool {
        steps.contains(&self.step)
    }

    /// The degree the bar's chord stands on: 0 is the first of the scale.
    fn chord(&self, lists: &[[i32; 8]]) -> i32 {
        if self.ending() {
            return lists[0][0];
        }
        // Verse, verse, chorus, verse ... from this song's two lists.
        let chorus = matches!(self.bar / 8 % 4, 2);
        let list = (self.song as usize * 2 + usize::from(chorus)) % lists.len();
        lists[list][self.bar as usize % 8]
    }

    /// The tune's note at this moment, in scale degrees, if one starts here. `busy` 0..1.
    fn tune(&self, chord: i32, busy: f32) -> Option<i32> {
        // Four bars that come back, with another ending each second time.
        let part = self.bar / 8 % 4;
        let part = if part == 2 { 1 } else { 0 };
        let line = self.bar % 4 + if self.bar % 8 == 7 { 4 } else { 0 };
        let mut dice = Noise::new(1 + self.song * 977 + part * 131 + line * 17);
        let mut roll = || dice.next() * 0.5 + 0.5;
        for _ in 0..4 {
            roll();
        }
        let mut degree = chord + [0, 2, 4][(roll() * 2.99) as usize];
        for step in 0..=self.step {
            let strong = [0.95, 0.0, 0.25, 0.0, 0.7, 0.0, 0.45, 0.05][step as usize % 8];
            let (start, turn) = (roll() < strong * busy, roll());
            if !start {
                continue;
            }
            degree += [-2, -1, -1, 1, 1, 2][(turn * 5.99) as usize];
            // On the beat, a note of the chord.
            if step % 8 == 0 && !matches!((degree - chord).rem_euclid(7), 0 | 2 | 4) {
                degree -= 1;
            }
            // Within an octave and a bit.
            degree = match degree {
                d if d > 9 => d - 7,
                d if d < -2 => d + 7,
                d => d,
            };
            if step == self.step {
                return Some(degree);
            }
        }
        None
    }
}

/// A degree of the major scale above `root`, a MIDI note.
fn note(root: i32, degree: i32) -> i32 {
    root + 12 * degree.div_euclid(7) + MAJOR[degree.rem_euclid(7) as usize]
}

/// The same chord note, moved by octaves to lie at `low` or within the octave above it.
pub(super) fn near(note: i32, low: i32) -> i32 {
    low + (note - low).rem_euclid(12)
}

fn pluck(band: &mut Band, note: i32, level: f32, soft: f32, seconds: f32) {
    let string: &mut Pluck = band.strings.free();
    string.play(note, level, soft, seconds);
}

/// Two guitars on a porch, and somebody with brushes.
fn porchlight(band: &mut Band, m: Moment) {
    const CHORDS: [[i32; 8]; 4] = [
        [0, 0, 3, 0, 5, 3, 4, 4],
        [3, 4, 0, 5, 3, 4, 0, 0],
        [0, 4, 5, 3, 0, 4, 3, 3],
        [5, 3, 0, 4, 5, 3, 4, 4],
    ];
    let root = [55, 60, 57, 62][m.song as usize % 4];
    let chord = m.chord(&CHORDS);
    let tone = |third: i32, low: i32| near(note(root, chord + third), low);
    if m.ending() {
        if m.bar == BARS - 2 && m.step < 6 {
            let i = m.step as i32;
            pluck(
                band,
                tone([0, 4, 0, 2, 4, 0][i as usize], 43 + 4 * i),
                0.5,
                0.4,
                5.0,
            );
        }
        return;
    }
    // The thumb goes between two low strings while the fingers find the chord above it.
    if m.step % 4 == 0 {
        let low = if m.step % 8 == 0 {
            tone(0, 40)
        } else {
            tone(4, 45)
        };
        pluck(band, low, 0.55, 0.75, 1.8);
    }
    let finger = match m.step {
        2 => Some(tone(2, 57)),
        6 => Some(tone(0, 62)),
        8 => Some(tone(4, 60)),
        10 => Some(tone(2, 57)),
        13 | 14 if m.step % 2 == m.bar % 2 => Some(tone(0, 62)),
        _ => None,
    };
    if let Some(finger) = finger {
        pluck(band, finger, 0.34, 0.35, 2.2);
    }
    // The second guitar waits a verse, and rests between its lines.
    if m.bar >= 4
        && m.bar % 4 != 3
        && let Some(degree) = m.tune(chord, 0.75)
    {
        pluck(band, note(root + 12, degree), 0.62, 0.15, 2.6);
    }
    if m.bar >= 8 {
        if m.on(&[4, 12]) {
            band.drums.hit(Drum::Brush, 0.55);
        } else if m.step % 2 == 0 {
            band.drums.hit(Drum::Brush, 0.16);
        }
        if m.on(&[0, 10]) {
            band.drums.hit(Drum::Kick, 0.4);
        }
    }
}

/// A synthesizer, a drum machine, and nobody else on the road.
fn night_drive(band: &mut Band, m: Moment) {
    // The scale's sixth is home: minor.
    const CHORDS: [[i32; 8]; 4] = [
        [5, 5, 3, 3, 0, 0, 4, 4],
        [3, 4, 5, 5, 3, 4, 0, 4],
        [5, 3, 0, 4, 5, 3, 1, 4],
        [1, 1, 5, 5, 3, 3, 4, 4],
    ];
    let root = [60, 58, 63, 55][m.song as usize % 4];
    let chord = m.chord(&CHORDS);
    let chord = if m.ending() { 5 } else { chord };
    let tone = |third: i32, low: i32| near(note(root, chord + third), low);
    if m.step == 0 && m.bar != BARS - 1 {
        for (third, low) in [(0, 52), (2, 55), (4, 59), (1, 64)] {
            band.pad
                .free()
                .play(tone(third, low), 0.20, m.length * 15.0);
        }
    }
    if m.ending() {
        return;
    }
    let full = m.bar >= 8 && !(24..28).contains(&m.bar);
    // Up and over the chord, in sixteenths, brighter as the song goes on.
    let turn = [0, 2, 4, 7, 4, 2, 9, 4][(m.step + m.bar % 2 * 4) as usize % 8];
    let level = if m.step % 4 == 0 { 0.30 } else { 0.21 };
    let arp = note(near(note(root, chord), 57), 0) + [0, 7, 12][turn as usize % 3];
    let arp = if turn == 2 { tone(2, 60) } else { arp };
    band.arp.free().play(arp, level, m.length * 0.7);
    if m.bar >= 4 && m.step % 2 == 0 {
        let up = if m.on(&[6, 14]) { 12 } else { 0 };
        band.bass
            .free()
            .play(tone(0, 33) + up, 0.55, m.length * 1.5);
    }
    if full {
        if m.step % 4 == 0 {
            band.drums.hit(Drum::Kick, 0.85);
        }
        if m.on(&[4, 12]) {
            band.drums.hit(Drum::Snare, 0.55);
        }
        if m.step % 2 == 0 {
            band.drums
                .hit(Drum::Hat, if m.step % 4 == 2 { 0.30 } else { 0.12 });
        }
    }
    if m.bar >= 16
        && let Some(degree) = m.tune(chord, 0.6)
    {
        band.lead
            .free()
            .play(note(root + 12, degree), 0.50, m.length * 3.2);
    }
}

/// Late, slow, and in no hurry to get home.
fn blue_hour(band: &mut Band, m: Moment) {
    const CHORDS: [[i32; 8]; 4] = [
        [1, 4, 0, 5, 1, 4, 0, 0],
        [3, 2, 1, 4, 3, 2, 1, 4],
        [0, 5, 1, 4, 2, 5, 1, 4],
        [5, 1, 4, 0, 3, 1, 4, 4],
    ];
    let root = [65, 63, 60, 67][m.song as usize % 4];
    let chord = m.chord(&CHORDS);
    let tone = |third: i32, low: i32| near(note(root, chord + third), low);
    let beat = m.length * 4.0;
    // Third, seventh and ninth on the piano; the bass has the rest.
    let stab = if m.bar % 2 == 0 { [0, 10] } else { [3, 8] };
    if (m.on(&stab) && !m.ending()) || (m.bar == BARS - 2 && m.step == 0) {
        let held = if m.ending() { beat * 5.0 } else { beat * 1.3 };
        for (third, low) in [(2, 53), (6, 56), (1, 60), (4, 63)] {
            let level = if m.step == 0 { 0.22 } else { 0.17 };
            band.keys.free().play(tone(third, low), level, held);
        }
    }
    if m.ending() {
        return;
    }
    let bass = match m.step {
        0 => Some(tone(0, 34)),
        6 => Some(tone(4, 34)),
        8 => Some(tone(0, 34)),
        14 if m.bar % 2 == 1 => Some(tone(2, 34)),
        _ => None,
    };
    if let Some(bass) = bass {
        pluck(band, bass.max(36), 0.95, 0.95, 1.4);
    }
    if m.bar >= 4 {
        brushes(band, &m);
    }
    if m.bar >= 8
        && m.bar % 4 != 3
        && let Some(degree) = m.tune(chord, 0.65)
    {
        band.keys
            .free()
            .play(note(root + 12, degree), 0.36, beat * 0.9);
    }
}

fn brushes(band: &mut Band, m: &Moment) {
    if m.on(&[0, 7, 10]) {
        band.drums
            .hit(Drum::Kick, if m.step == 7 { 0.35 } else { 0.62 });
    }
    if m.on(&[4, 12]) {
        band.drums.hit(Drum::Snare, 0.34);
    }
    if m.step % 2 == 0 || (m.step == 15 && m.bar % 4 == 3) {
        band.drums
            .hit(Drum::Hat, if m.step % 4 == 2 { 0.20 } else { 0.12 });
    }
}
