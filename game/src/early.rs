//! What isn't there yet when the game starts, such as the rain or the smoke of tyres, is drawn once
//! early, empty, so that its shader is ready before the first drop and no picture comes late. But
//! not in the very first frames: the loading page waits for those (`web/pipelines.js`), and nobody
//! should wait for rain while the sun shines.

use bevy::diagnostic::FrameCount;

const FIRST: u32 = 40;
/// So many frames are enough for the shader to be asked for.
const LAST: u32 = 160;

/// Whether now is the time to be drawn, empty.
pub fn getting_ready(frames: &FrameCount) -> bool {
    (FIRST..LAST).contains(&frames.0)
}

/// The one frame in which it begins.
pub fn begins(frames: &FrameCount) -> bool {
    frames.0 == FIRST
}

/// The one frame after which it's over.
pub fn ends(frames: &FrameCount) -> bool {
    frames.0 == LAST
}
