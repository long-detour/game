//! What `web/sound.js` calls, from the browser's sound thread. Plain numbers, so it needs no glue.

use crate::{Around, Drive, Ground, Kind, Smash, Synth};
use std::{cell::RefCell, ptr::addr_of_mut};

/// The browser asks for 128 samples at a time; some may ask for more one day.
const MOST: usize = 1024;

struct Player {
    synth: Synth,
    /// Where the page puts an engine's file.
    file: Vec<u8>,
    out: [[f32; MOST]; 2],
}

thread_local!(static PLAYER: RefCell<Option<Box<Player>>> = const { RefCell::new(None) });

#[unsafe(no_mangle)]
extern "C" fn start(sample_rate: f32) {
    PLAYER.set(Some(Box::new(Player {
        synth: Synth::new(sample_rate),
        file: vec![],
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
    rub: f32,
    weak: f32,
    pushed: f32,
    burst: f32,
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
                rub,
                weak,
                pushed,
                burst,
            });
        }
    });
}

#[unsafe(no_mangle)]
extern "C" fn around(
    rain: f32,
    horn: f32,
    right: f32,
    ahead: f32,
    speed: f32,
    rpm: f32,
    other_horn: f32,
    inside: f32,
    wiper: f32,
    wings: f32,
    step: f32,
    soft: f32,
    door: f32,
    away: f32,
    fire: f32,
    shore: f32,
    night: f32,
    train: f32,
    whistle: f32,
    cafe: f32,
    ting: f32,
) {
    PLAYER.with_borrow_mut(|player| {
        if let Some(player) = player {
            player.synth.around(Around {
                rain,
                horn,
                right,
                ahead,
                speed,
                rpm,
                other_horn,
                inside,
                wiper,
                wings,
                step,
                soft,
                door,
                away,
                fire,
                shore,
                night,
                train,
                whistle,
                cafe,
                ting,
            });
        }
    });
}

#[unsafe(no_mangle)]
extern "C" fn smash(
    metal: f32,
    scrape: f32,
    glass: f32,
    plastic: f32,
    leaves: f32,
    water: f32,
    right: f32,
) {
    PLAYER.with_borrow_mut(|player| {
        if let Some(player) = player {
            player.synth.smash(Smash {
                metal,
                scrape,
                glass,
                plastic,
                leaves,
                water,
                right,
            });
        }
    });
}

#[unsafe(no_mangle)]
extern "C" fn thunder(metres: f32) {
    PLAYER.with_borrow_mut(|player| {
        if let Some(player) = player {
            player.synth.thunder(metres);
        }
    });
}

#[unsafe(no_mangle)]
extern "C" fn bang(metres: f32) {
    PLAYER.with_borrow_mut(|player| {
        if let Some(player) = player {
            player.synth.bang(metres);
        }
    });
}

/// Makes room for an engine's file of so many bytes, and says where.
#[unsafe(no_mangle)]
extern "C" fn room(bytes: usize) -> *mut u8 {
    PLAYER.with_borrow_mut(|player| match player {
        Some(player) => {
            player.file = vec![0; bytes];
            player.file.as_mut_ptr()
        }
        None => std::ptr::null_mut(),
    })
}

/// The file is there: from now on the car has that engine, a V8 or a six.
#[unsafe(no_mangle)]
extern "C" fn engine(v8: u32) {
    PLAYER.with_borrow_mut(|player| {
        if let Some(player) = player {
            let file = std::mem::take(&mut player.file);
            player
                .synth
                .engine(&file, if v8 == 1 { Kind::V8 } else { Kind::Six });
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
        let Player { synth, out, .. } = &mut **player;
        let [left, right] = out;
        synth.render(&mut left[..count], &mut right[..count]);
        addr_of_mut!(*out).cast::<f32>().cast_const()
    })
}
