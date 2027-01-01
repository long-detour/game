//! Banks of grass behind the rails, as they pile them up round a race track for people to see from.
//! Only where no other part of the lap is near: there'd be a step where the two meet.

use crate::{Side, noise::smoothstep};

#[derive(Debug)]
pub struct Bank {
    /// Metres along.
    pub from: f32,
    pub to: f32,
    pub side: Side,
    /// How high its level top is above the land.
    pub high: f32,
    /// Whether trees grow on it. Without them there's a stand on top.
    pub wooded: bool,
}

pub const BANKS: [Bank; 4] = [
    bank(1700.0, 2050.0, Side::Left, 9.0, true),
    bank(2790.0, 2990.0, Side::Left, 6.0, true),
    bank(3480.0, 3860.0, Side::Left, 11.0, false),
    bank(3990.0, 4200.0, Side::Right, 7.0, true),
];

const fn bank(from: f32, to: f32, side: Side, high: f32, wooded: bool) -> Bank {
    Bank {
        from,
        to,
        side,
        high,
        wooded,
    }
}

/// Metres from the track's middle: where it begins to rise, its level top, and where it ends.
const FOOT: f32 = 22.5;
pub const CREST: f32 = 51.0;
const BACK: f32 = 76.0;
const END: f32 = 106.0;
/// Metres along in which it rises to its height, and sinks again.
const SOFT: f32 = 80.0;

impl Bank {
    /// The one that's there, if any.
    pub fn at(s: f32, side: f32) -> Option<&'static Self> {
        BANKS
            .iter()
            .find(|b| b.side.sign() == side && (b.from..b.to).contains(&s))
    }

    /// How much higher the land is there.
    pub fn up(s: f32, lateral: f32) -> f32 {
        let out = lateral.abs();
        if !(FOOT..END).contains(&out) {
            return 0.0;
        }
        Self::at(s, lateral.signum()).map_or(0.0, |b| {
            let along =
                smoothstep(b.from, b.from + SOFT, s) * (1.0 - smoothstep(b.to - SOFT, b.to, s));
            b.high * along * smoothstep(FOOT, CREST, out) * (1.0 - smoothstep(BACK, END, out))
        })
    }
}
