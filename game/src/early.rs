//! What isn't there when the game starts, such as rain or a train, is drawn once early, empty or out
//! of sight, so that its shader is ready before it first comes and no picture is late. But not in the
//! very first frames: the loading page waits for all that those draw (`web/pipelines.js`), and nobody
//! should wait for rain while the sun shines.

use bevy::{diagnostic::FrameCount, ecs::system::SystemParam, prelude::*};

const FIRST: u32 = 40;
/// So many frames are enough for the shader to be asked for.
const LAST: u32 = 160;

/// A system that draws such a thing asks this.
#[derive(SystemParam)]
pub struct Early<'w>(Res<'w, FrameCount>);

impl Early<'_> {
    /// Now is the time to be drawn, whether it's there or not.
    pub fn getting_ready(&self) -> bool {
        (FIRST..LAST).contains(&self.0.0)
    }

    /// It's too early for anything the loading page needn't wait for.
    pub fn waits(&self) -> bool {
        self.0.0 < FIRST
    }

    /// The one frame in which that begins, and the one in which it's over.
    pub fn begins(&self) -> bool {
        self.0.0 == FIRST
    }
    pub fn ends(&self) -> bool {
        self.0.0 == LAST
    }

    /// The second frame: what the first has sent to the graphics card is there.
    pub fn second(&self) -> bool {
        self.0.0 == 1
    }

    /// The first moments of the game, when everything is put in its place.
    pub fn starts(&self) -> bool {
        self.0.0 < 2
    }
}
