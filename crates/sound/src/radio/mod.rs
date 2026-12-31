//! The car's radio: three stations whose music is made as it plays. They go on without you:
//! come back to one later and its song has moved on.

mod jukebox;
mod songs;
mod voices;

pub use jukebox::Jukebox;
pub use songs::STATIONS;

use crate::dsp::{Glide, LowPass, Noise, Svf};
use songs::Moment;
use voices::{Drums, Key, Lead, Patch, Pluck, Poly, Room};

/// Everybody who can play, and the room they are in.
pub(crate) struct Band {
    strings: Poly<Pluck>,
    keys: Poly<Key>,
    pad: Poly<Lead>,
    arp: Poly<Lead>,
    bass: Poly<Lead>,
    lead: Poly<Lead>,
    drums: Drums,
    room: Room,
}

impl Band {
    fn new(rate: f32) -> Self {
        let synth = |count, patch| Poly::new(count, |_| Lead::new(rate, patch));
        Self {
            strings: Poly::new(10, |i| Pluck::new(rate, i)),
            keys: Poly::new(10, |_| Key::new(rate)),
            pad: synth(
                8,
                Patch {
                    attack: 0.35,
                    release: 0.30,
                    bright: 700.0,
                    dull: 1500.0,
                    close: 1.5,
                    q: 0.7,
                    wide: 0.004,
                },
            ),
            arp: synth(
                4,
                Patch {
                    attack: 0.003,
                    release: 0.05,
                    bright: 3800.0,
                    dull: 500.0,
                    close: 0.09,
                    q: 1.8,
                    wide: 0.002,
                },
            ),
            bass: synth(
                2,
                Patch {
                    attack: 0.004,
                    release: 0.03,
                    bright: 1400.0,
                    dull: 260.0,
                    close: 0.10,
                    q: 1.2,
                    wide: 0.001,
                },
            ),
            lead: synth(
                3,
                Patch {
                    attack: 0.03,
                    release: 0.14,
                    bright: 2600.0,
                    dull: 1500.0,
                    close: 0.4,
                    q: 0.9,
                    wide: 0.003,
                },
            ),
            drums: Drums::new(rate),
            room: Room::new(rate),
        }
    }

    fn next(&mut self) -> [f32; 2] {
        // The synthesizers duck under the kick, and come back.
        let duck = 1.0 - 0.55 * (-self.drums.since_kick() * 9.0).exp();
        let strings = self.strings.sum(Pluck::next);
        let keys = self.keys.sum(Key::next);
        let pad = self.pad.sum(Lead::next) * duck;
        let arp = self.arp.sum(Lead::next) * duck;
        let lead = self.lead.sum(Lead::next);
        let bass = self.bass.sum(Lead::next) * duck;
        let drums = self.drums.next();
        let dry = strings + keys + bass + drums + 0.8 * (pad + arp + lead);
        let wet = self
            .room
            .next(0.30 * (strings + keys) + 0.5 * (pad + arp + lead) + 0.10 * drums);
        [dry + wet[0], dry + wet[1]]
    }
}

pub struct Radio {
    rate: f32,
    /// Samples since the car was built: what the stations go by.
    clock: u64,
    /// 0 is off; the stations count from 1.
    station: usize,
    /// The sixteenth that's playing.
    at: Option<u32>,
    band: Band,
    /// Seconds since the dial moved.
    turned: f32,
    noise: Noise,
    whistle: Svf,
    gain: f32,
    volume: Glide,
    low: [LowPass; 2],
    high: [LowPass; 2],
}

/// Seconds of static between two stations.
const STATIC: f32 = 0.45;

impl Radio {
    pub fn new(rate: f32) -> Self {
        Self {
            rate,
            clock: 0,
            station: 0,
            at: None,
            band: Band::new(rate),
            turned: 9.0,
            noise: Noise::new(1933),
            whistle: Svf::new(rate),
            gain: 1.0,
            volume: Glide::new(rate, 0.05),
            low: [0; 2].map(|_| LowPass::new(rate)),
            high: [0; 2].map(|_| LowPass::new(rate)),
        }
    }

    /// 0 turns it off, 1.. chooses a station. A number there's no station for is off too.
    pub fn tune(&mut self, station: usize) {
        let station = if station > STATIONS.len() { 0 } else { station };
        if station != self.station {
            (self.station, self.at, self.turned) = (station, None, 0.0);
        }
    }

    pub fn next(&mut self) -> [f32; 2] {
        self.clock += 1;
        let on = self.station > 0;
        let volume = self.volume.next(if on { 1.0 } else { 0.0 });
        self.turned += 1.0 / self.rate;
        if !on && volume < 1e-4 {
            return [0.0; 2];
        }
        if on && self.turned > STATIC * 0.5 {
            let station = &STATIONS[self.station - 1];
            self.gain = station.gain;
            let length = 15.0 / station.beats_a_minute;
            // The stations play whether the radio is on or not.
            let since = self.clock as f64 / f64::from(self.rate) / f64::from(length);
            let step = since as u32;
            let late = if step % 2 == 1 { station.swing } else { 0.0 };
            if self.at != Some(step) && since.fract() as f32 >= late {
                self.at = Some(step);
                (station.play)(&mut self.band, Moment::new(step, length));
            }
        }
        let music = self.band.next();
        // Static, with a whistle sliding through it, gives way to the station.
        let tuning = (1.0 - self.turned / STATIC).max(0.0);
        let hiss = self.noise.next();
        let whistle = self
            .whistle
            .next(hiss, 500.0 + 2600.0 * (1.0 - tuning), 12.0)
            .band;
        let between = (0.10 * hiss + 0.5 * whistle) * tuning.sqrt();
        std::array::from_fn(|i| {
            // Small speakers in the doors: little under 100 Hz, little over 6 kHz.
            let x = (music[i] * self.gain * (1.0 - tuning) + between) * volume;
            let bass = self.low[i].next(x, 90.0);
            let x = self.high[i].next(x - bass, 6000.0);
            (x * 1.3).tanh() * 0.42
        })
    }
}
