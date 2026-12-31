//! What a crash sounds like, as the game sees it: how much metal gave way, and how near.

use super::Battered;
use crate::{drive::Drive, sound::Around};
use bevy::prelude::*;
use car::Car;
use wreck::Wreck;

/// Metres at which a crash is half as loud as your own.
const HALF: f32 = 12.0;

/// Where it's heard from.
pub struct Ears {
    at: Vec3,
    right: Vec3,
}

impl Ears {
    pub fn of(drive: &Drive) -> Self {
        Self {
            at: drive.car.pos,
            right: drive.car.model().1 * Vec3::X,
        }
    }

    /// How loud something there is, 0 to 1, and how far to the right, -1 to 1.
    pub fn hear(&self, there: Vec3) -> (f32, f32) {
        let way = there - self.at;
        let far = way.length();
        (
            1.0 / (1.0 + (far / HALF).powi(2)),
            self.right.dot(way) / far.max(4.0),
        )
    }
}

impl Battered {
    /// Tells the sound what this car has been through since the last frame.
    pub fn heard(&mut self, car: &Car, wreck: &Wreck, ears: &Ears, around: &mut Around) {
        let joules = (wreck.taken - self.taken).max(0.0);
        self.taken = wreck.taken;
        let scraping = self.scrape.1 > 0.0;
        if joules == 0.0 && !scraping {
            return;
        }
        let (near, right) = ears.hear(car.pos);
        let smash = &mut around.smash;
        smash.metal += joules / 1000.0 * near;
        if scraping {
            smash.scrape = smash.scrape.max((car.speed() / 25.0).min(1.0) * near);
        }
        smash.right = right;
    }
}
