//! What `web/sound.js` calls, from the browser's sound thread. Plain numbers, so it needs no glue.

use crate::{Drive, Ground, Synth};
use std::{cell::RefCell, ptr::addr_of_mut};

/// The browser asks for 128 samples at a time; some may ask for more one day.
const MOST: usize = 1024;

struct Player {
    synth: Synth,
    out: [[f32; MOST]; 2],
}

thread_local!(static PLAYER: RefCell<Option<Box<Player>>> = const { RefCell::new(None) });

#[unsafe(no_mangle)]
extern "C" fn start(sample_rate: f32) {
    PLAYER.set(Some(Box::new(Player {
        synth: Synth::new(sample_rate),
        out: [[0.0; MOST]; 2],
    })));
}

#[unsafe(no_mangle)]
extern "C" fn set(
    speed: f32,
    rpm: f32,
    throttle: f32,
    gear: i32,
    slip_front: f32,
    slip_rear: f32,
    ground: i32,
    contact: f32,
    bump: f32,
) {
    PLAYER.with_borrow_mut(|player| {
        if let Some(player) = player {
            player.synth.set(Drive {
                speed,
                rpm,
                throttle,
                gear,
                slip_front,
                slip_rear,
                ground: match ground {
                    0 => Ground::Asphalt,
                    1 => Ground::Gravel,
                    _ => Ground::Grass,
                },
                contact,
                bump,
            });
        }
    });
}

/// 0 is off, 1.. the stations.
#[unsafe(no_mangle)]
extern "C" fn tune(station: usize) {
    PLAYER.with_borrow_mut(|player| {
        if let Some(player) = player {
            player.synth.tune(station);
        }
    });
}

/// Makes `count` samples a side and returns where they are: left, then right `MOST` floats on.
#[unsafe(no_mangle)]
extern "C" fn render(count: usize) -> *const f32 {
    PLAYER.with_borrow_mut(|player| {
        let Some(player) = player else {
            return std::ptr::null();
        };
        let count = count.min(MOST);
        let Player { synth, out } = &mut **player;
        let [left, right] = out;
        synth.render(&mut left[..count], &mut right[..count]);
        addr_of_mut!(*out).cast::<f32>().cast_const()
    })
}
