//! The car's sound, made from numbers: engine, tyres, wind, a radio, and
//! what goes on around it. No samples and no game engine, so a
//! test can listen to it, and in the browser it runs on the sound card's own thread (`web.rs`).

mod around;
mod bang;
mod bark;
mod cabin;
mod crash;
mod door;
mod dsp;
mod engine;
mod evening;
mod feet;
mod fire;
mod lake;
mod limp;
mod looped;
mod pipes;
mod radio;
mod revs;
mod road_noise;
mod splash;
mod thunder;
mod ting;
mod train;
#[cfg(target_arch = "wasm32")]
mod web;

pub use around::Around;
use around::Surroundings;
use bark::Bark;
use cabin::Cabin;
use crash::Crash;
pub use crash::Smash;
use door::Door;
use dsp::{Glide, Noise};
use engine::Engine;
use evening::Evening;
use feet::Feet;
use limp::Limp;
pub use looped::Kind;
use looped::Looped;
use pipes::Pipes;
pub use radio::STATIONS;
use radio::{Jukebox, Radio};
use revs::Revs;
use road_noise::{Tyres, Wind};
use ting::Ting;

/// What the wheels are on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Ground {
    #[default]
    Asphalt,
    Gravel,
    Grass,
}

/// What the car is doing. The game sends this once a frame; the synth glides between two of them.
#[derive(Clone, Copy, Debug, Default)]
pub struct Drive {
    /// Metres a second, never negative.
    pub speed: f32,
    pub rpm: f32,
    /// How hard the engine pulls, 0..1. Zero is a lifted foot.
    pub throttle: f32,
    /// A change of gear is heard as a soft clunk.
    pub gear: i32,
    /// How much the front and rear tyres slide: 0 grips, 1 slides fully.
    pub slip_front: f32,
    pub slip_rear: f32,
    pub ground: Ground,
    /// 0..1: how much of the car's weight is on its wheels. 0 in the air.
    pub contact: f32,
    /// 0..1: a knock from the suspension this frame.
    pub bump: f32,
    /// 0..1: how hard bent metal rubs on a tyre.
    pub rub: f32,
    /// 0..1: how much of its pull the engine has lost. It misses some of its beats.
    pub weak: f32,
    /// 0..1: how much the boost pushes.
    pub pushed: f32,
    /// 0..1: an orange flame bursts out of the exhaust this frame, so strong.
    pub burst: f32,
}

/// How loud each part is. For tests, and for somebody who wants to hear one alone.
#[derive(Clone, Copy, Debug)]
pub struct Mix {
    pub engine: f32,
    pub tyres: f32,
    pub wind: f32,
    pub evening: f32,
    pub radio: f32,
    pub around: f32,
    pub crash: f32,
}

impl Default for Mix {
    fn default() -> Self {
        Self {
            engine: 1.0,
            tyres: 1.0,
            wind: 1.0,
            evening: 1.0,
            radio: 1.0,
            around: 1.0,
            crash: 1.0,
        }
    }
}

pub struct Synth {
    rate: f32,
    pub mix: Mix,
    now: Drive,
    near: Around,
    surroundings: Surroundings,
    engine: Engine,
    /// The car's own engine once its loops are there, in place of the one above.
    looped: Option<Looped>,
    pipes: Pipes,
    tyres: Tyres,
    wind: Wind,
    evening: Evening,
    radio: Radio,
    thump: Thump,
    crash: Crash,
    limp: Limp,
    cabin: Cabin,
    feet: Feet,
    bangs: bang::Bangs,
    door: Door,
    ting: Ting,
    bark: Bark,
    jukebox: Jukebox,
    /// How much of the radio is left where you are.
    radio_left: Glide,
    fade: Glide,
}

impl Synth {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            rate: sample_rate,
            mix: Mix::default(),
            now: Drive::default(),
            near: Around::default(),
            surroundings: Surroundings::new(sample_rate),
            engine: Engine::new(sample_rate),
            looped: None,
            pipes: Pipes::new(sample_rate),
            tyres: Tyres::new(sample_rate),
            wind: Wind::new(sample_rate),
            evening: Evening::new(sample_rate),
            radio: Radio::new(sample_rate),
            thump: Thump::new(sample_rate),
            crash: Crash::new(sample_rate),
            limp: Limp::new(sample_rate),
            cabin: Cabin::new(sample_rate),
            feet: Feet::new(sample_rate),
            bangs: bang::Bangs::new(sample_rate),
            door: Door::new(sample_rate),
            ting: Ting::new(sample_rate),
            bark: Bark::new(sample_rate),
            jukebox: Jukebox::new(sample_rate),
            radio_left: Glide::new(sample_rate, 0.1),
            fade: Glide::new(sample_rate, 0.4),
        }
    }

    pub fn set(&mut self, drive: Drive) {
        if drive.gear != self.now.gear {
            self.thump.hit(0.22);
        }
        if drive.bump > 0.05 {
            self.thump.hit(drive.bump.min(1.0));
        }
        if drive.burst > 0.0 {
            self.pipes.burst(drive.burst);
        }
        self.now = drive;
    }

    /// Gives the car the engine in this file, see `revs.rs`. Says whether it was one.
    pub fn engine(&mut self, file: &[u8], kind: Kind) -> bool {
        let revs = Revs::read(file);
        let read = revs.is_some();
        if let Some(revs) = revs {
            self.looped = Some(Looped::new(self.rate, revs, kind));
        }
        read
    }

    pub fn around(&mut self, around: Around) {
        self.cabin.set(&around);
        self.feet.set(&around);
        self.door.set(&around);
        self.ting.set(&around);
        self.bark.set(&around);
        self.near = around;
    }

    /// What was smashed since the last frame; every frame while there's anything.
    pub fn smash(&mut self, now: Smash) {
        self.crash.smash(now);
    }

    /// Lightning struck this many metres away: call it with the flash, the thunder comes later.
    pub fn thunder(&mut self, metres: f32) {
        self.surroundings.thunder(metres);
    }

    /// Fireworks burst this many metres away: the sound comes later, like thunder.
    pub fn bang(&mut self, metres: f32) {
        self.bangs.bang(metres);
    }

    /// Chooses one of `STATIONS`, counted from 1. 0 turns the radio off.
    pub fn tune(&mut self, station: usize) {
        self.radio.tune(station);
    }

    /// Fills `left` and `right`, which are equally long.
    pub fn render(&mut self, left: &mut [f32], right: &mut [f32]) {
        for (l, r) in left.iter_mut().zip(right) {
            let note = match &mut self.looped {
                Some(looped) => looped.next(&self.now),
                None => self.engine.next(&self.now),
            };
            let pipes = self.pipes.next(&self.now);
            let engine = [0, 1].map(|i| (note[i] + pipes[i]) * self.mix.engine);
            let tyres = self.tyres.next(&self.now);
            let wind = self.wind.next(&self.now);
            let evening = self.evening.next(&self.now);
            let far = self.near.away / 5.0;
            let left = self.radio_left.next(1.0 / (1.0 + far * far));
            let radio = self.radio.next().map(|s| s * left);
            let bangs = self.bangs.next();
            let around = self.surroundings.next(&self.near).map(|s| s + bangs);
            let thump = (self.thump.next() + self.limp.next(&self.now)) * self.mix.tyres;
            let crash = self.crash.next();
            let near = (self.feet.next() + self.door.next() + self.ting.next() + self.bark.next())
                * self.mix.around;
            let cafe = self.jukebox.next(self.near.cafe);
            // Walls keep the night out.
            let indoors = (self.near.cafe * 2.0 - 1.0).max(0.0);
            let fade = self.fade.next(1.0);
            let outside = [0, 1].map(|i| {
                engine[i]
                    + tyres[i] * self.mix.tyres
                    + wind[i] * self.mix.wind
                    + evening[i] * self.mix.evening
                    + around[i] * self.mix.around
            });
            let heard = self
                .cabin
                .next(outside, &self.near)
                .map(|s| s * (1.0 - 0.75 * indoors));
            let side = |i: usize| {
                let sum = heard[i]
                    + radio[i] * self.mix.radio
                    + crash[i] * self.mix.crash
                    + thump
                    + near
                    + cafe[i] * self.mix.around;
                // Never clips, however much happens at once.
                (sum * fade).tanh()
            };
            (*l, *r) = (side(0), side(1));
        }
    }
}

/// A dull knock: the suspension over a bump, or a gear going in.
struct Thump {
    rate: f32,
    age: f32,
    size: f32,
    noise: Noise,
}

impl Thump {
    fn new(rate: f32) -> Self {
        Self {
            rate,
            age: 1.0,
            size: 0.0,
            noise: Noise::new(77),
        }
    }

    fn hit(&mut self, size: f32) {
        // A knock during a louder one is lost in it.
        if self.age > 0.12 || size > self.size {
            (self.age, self.size) = (0.0, size);
        }
    }

    fn next(&mut self) -> f32 {
        if self.age > 0.4 {
            return 0.0;
        }
        let t = self.age;
        self.age += 1.0 / self.rate;
        // The pitch falls from 110 to 55 Hz.
        let phase = 55.0 * t + 55.0 * 0.03 * (1.0 - (-t / 0.03).exp());
        let attack = (t / 0.002).min(1.0);
        let body = (phase * std::f32::consts::TAU).sin() * (-t / 0.07).exp();
        let click = self.noise.next() * (-t / 0.008).exp() * 0.25;
        (body + click) * attack * self.size * 0.45
    }
}
