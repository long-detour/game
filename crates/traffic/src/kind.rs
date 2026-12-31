//! Somebody stops to see whether you're all right. After a hard crash, if you just stand there, the
//! next one to come by goes over to the edge, waits a little, and drives on when you do.

use crate::{Other, Traffic};
use car::{Car, STEP};
use wreck::Wreck;

/// Joules within a second or two that make a crash worth stopping for.
const HARD: f32 = 8000.0;
/// Seconds you have to stand before anybody worries.
const WORRY: f32 = 1.5;
/// Metres short of you where they stop.
const SHORT: f32 = 11.0;
/// Seconds they stay.
const STAY: f32 = 19.0;
/// The last of them, to walk back to the car.
const BACK: f32 = 7.0;
/// Seconds somebody stays where they were hit hard.
const SHOCK: f32 = 15.0;
/// They have to be this far off, to have seen it and to be able to stop.
const SEES: std::ops::Range<f32> = 35.0..165.0;

/// What has happened to you, as the others see it.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Trouble {
    /// What the metal has taken, following a second or two behind.
    before: f32,
    crashed: bool,
    /// Seconds you've been standing since.
    stands: f32,
    /// Somebody has been already.
    helped: bool,
}

/// Whether this has just been a hard crash. `before` is what the metal had taken a moment ago.
fn hard(before: &mut f32, wreck: &Wreck) -> bool {
    let hard = wreck.taken - *before > HARD;
    *before += (wreck.taken - *before) * STEP / 1.5;
    hard
}

impl Trouble {
    fn look(&mut self, you: &Car, wreck: &Wreck) {
        if wreck.taken < self.before {
            // A whole car again.
            *self = Self::default();
        }
        self.crashed |= hard(&mut self.before, wreck);
        if you.speed().abs() < 1.0 {
            self.stands += STEP;
        } else if you.speed().abs() > 3.0 && self.stands > 0.0 {
            // You drive on, so it wasn't that bad.
            *self = Self {
                before: wreck.taken,
                ..Self::default()
            };
        }
    }

    pub(crate) fn needs_help(&self) -> bool {
        self.crashed && self.stands > WORRY
    }
}

/// Somebody on their way to help, or there.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Help {
    /// Where along the road they stop.
    pub at: f32,
    /// Seconds they still stay, once they stand.
    stays: f32,
}

impl Other {
    /// Nobody drives off from a hard crash as if nothing had happened.
    pub(crate) fn stay(&mut self, wreck: &Wreck) {
        if hard(&mut self.taken, wreck) {
            self.shaken = self.shaken.max(SHOCK);
        }
    }

    /// It has stopped for you, and whoever drives has time to come over. False when it's time to
    /// walk back.
    pub fn visits(&self) -> bool {
        self.speed.abs() < 0.4 && self.help.is_some_and(|help| help.stays > BACK)
    }

    /// Its hazard lights are on: it has stopped for you, or somebody ran into it.
    pub fn hazard(&self) -> bool {
        self.shaken > 0.0 || self.help.is_some()
    }
}

impl Traffic {
    /// You stand there after a crash: your hazard lights are on.
    pub fn you_need_help(&self) -> bool {
        self.trouble.needs_help()
    }

    /// Who has stopped for you, or is about to.
    pub fn helper(&self) -> Option<&Other> {
        self.others.iter().find(|other| other.help.is_some())
    }

    /// Finds somebody to stop, and lets them go again. `s` is where you are.
    pub(crate) fn be_kind(&mut self, you: &Car, wreck: &Wreck, s: f32) {
        self.trouble.look(you, wreck);
        let needs = self.trouble.needs_help();
        let mut busy = false;
        for other in &mut self.others {
            let Some(help) = &mut other.help else {
                continue;
            };
            busy = true;
            if other.speed.abs() < 0.4 {
                help.stays -= STEP;
            }
            if !needs {
                // Whoever has got out has to walk back first.
                let out = help.stays < STAY - 0.5;
                help.stays = help.stays.min(if out { BACK } else { 1.5 });
            }
            if help.stays <= 0.0 || other.shaken > 0.0 {
                other.help = None;
                // A short hoot, and round you if you're still in the way.
                other.answers = 0.3;
                other.patience = -0.65;
                self.trouble.helped = true;
            }
        }
        if busy || !needs || self.trouble.helped {
            return;
        }
        let next = self
            .others
            .iter_mut()
            .filter(|o| o.real && o.shaken == 0.0 && SEES.contains(&((s - o.s) * o.way)))
            .min_by(|a, b| (a.s - s).abs().total_cmp(&(b.s - s).abs()));
        if let Some(other) = next {
            other.help = Some(Help {
                at: s - SHORT * other.way,
                stays: STAY,
            });
        }
    }
}
