//! A few seconds of much more push, for as long as the key is down. Then it has to fill up again.

use crate::{Car, Input, STEP};

/// What it adds, m/s², and how fast it goes at most with it, m/s: there it has faded away.
const PUSH: f32 = 5.5;
const FASTEST: f32 = 92.0;
/// Seconds that a full one lasts, and that it takes to fill.
const LASTS: f32 = 4.5;
const FILLS: f32 = 14.0;
/// Seconds to come and to go: a blow in the back, but not a knock.
const COMES: f32 = 0.10;
const GOES: f32 = 0.25;

impl Car {
    pub(crate) fn boosts(&mut self, input: &Input) {
        self.spent &= input.boost;
        // It pushes through the tyres' grip on the road: not in the air, nor backwards, nor while braking.
        let holds = self.wheels[2].load > 0.0 || self.wheels[3].load > 0.0;
        let can = holds && self.gear > 0 && self.brake < 0.05 && !self.water.drowned();
        let on = input.boost && can && !self.spent;
        if on {
            self.boost = (self.boost - STEP / LASTS).max(0.0);
            self.spent = self.boost == 0.0;
        } else if !input.boost {
            self.boost = (self.boost + STEP / FILLS).min(1.0);
        }
        let (to, time) = if on { (1.0, COMES) } else { (0.0, GOES) };
        self.pushed += (to - self.pushed) * (STEP / time);
        if !on && self.pushed < 0.005 {
            self.pushed = 0.0;
        }
    }

    /// m/s², ahead.
    pub(crate) fn boosted(&self) -> f32 {
        PUSH * self.pushed * ((FASTEST - self.speed()) / 12.0).clamp(0.0, 1.0)
    }
}
