//! Every mile, in the order they're driven. To add one: a file here, and its two lines below.

mod mile_01;
mod mile_02;
mod mile_03;
mod mile_04;

use crate::Mile;

/// Not part of the trip: straight, flat and bare, for ever. `game/src/yardstick.rs` measures there.
pub fn yardstick() -> Mile {
    Mile::new("The yardstick", "silver-cocoa-53").mown()
}

pub fn all() -> Vec<Mile> {
    vec![
        mile_01::mile(), //
        mile_02::mile(),
        mile_03::mile(),
        mile_04::mile(),
    ]
}
