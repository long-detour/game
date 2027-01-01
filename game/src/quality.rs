//! How much the picture may cost: `low` for phones and old laptops, `normal` for an ordinary laptop
//! at 60 frames a second, `high` and `ultra` for what a strong graphics card can do beyond that.
//! What each of them has is in `Quality::has`, and nowhere else.

use crate::shot::Shot;
use bevy::{input::InputSystems, prelude::*};

/// The one that's set. It may change while somebody drives: `resource_changed::<Quality>` says when.
#[derive(Resource, Clone, Copy, Default, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Quality {
    Low,
    #[default]
    Normal,
    High,
    Ultra,
}

/// What a setting has. To add something demanding: a line here, one for each setting in
/// `Quality::has`, and a system that looks at it. Never anything one needs for playing: the same
/// road, cars and people are there in every setting.
#[derive(Clone, Copy, Debug)]
pub struct Has {
    /// Pixels along each side of the sun's shadow map, how many maps there are, one behind the
    /// other, and how far the last one goes, metres.
    pub shadows: usize,
    pub maps: usize,
    pub shaded: f32,
    /// Trees have all their branches so many times as far as in `Normal`. Below 1, their far
    /// pictures also turn from side to side in steps, which costs half as much: `look/far.wesl`.
    pub branches: f32,
    /// So many times as much grass grows.
    pub grass: f32,
    /// How large the image is that the lake mirrors its shore from, as a part of the window's width
    /// and height. 0: it mirrors only the sky.
    pub mirror: f32,
    /// Whether a wet road mirrors what's on the screen: cars, lamps, trees.
    pub wet_mirrors: bool,
}

impl Quality {
    pub const ALL: [Self; 4] = [Self::Low, Self::Normal, Self::High, Self::Ultra];

    pub fn has(self) -> Has {
        const NORMAL: Has = Has {
            shadows: 4096,
            maps: 1,
            shaded: 80.0,
            branches: 1.0,
            grass: 1.0,
            mirror: 0.0,
            wet_mirrors: false,
        };
        match self {
            Self::Low => Has {
                shadows: 2048,
                shaded: 60.0,
                branches: 0.7,
                grass: 0.6,
                ..NORMAL
            },
            Self::Normal => NORMAL,
            Self::High => Has {
                maps: 2,
                shaded: 160.0,
                branches: 1.7,
                grass: 2.0,
                mirror: 0.5,
                wet_mirrors: true,
                ..NORMAL
            },
            Self::Ultra => Has {
                maps: 3,
                shaded: 300.0,
                branches: 2.8,
                grass: 3.0,
                mirror: 1.0,
                wet_mirrors: true,
                ..NORMAL
            },
        }
    }

    /// As in `?quality=high` and `--quality high`.
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|one| format!("{one:?}").eq_ignore_ascii_case(name))
    }
}

pub struct QualityPlugin;

impl Plugin for QualityPlugin {
    fn build(&self, app: &mut App) {
        let shot = app.world().get_resource::<Shot>();
        let asked = shot.and_then(|shot| shot.quality);
        app.insert_resource(asked.unwrap_or_else(|| chosen().unwrap_or_default()))
            .add_systems(First, listen.run_if(not(resource_exists::<Shot>)))
            .add_systems(PreUpdate, stand_still.after(InputSystems));
    }
}

/// The page has the menu, and remembers what was chosen: `web/quality.js`.
fn listen(mut quality: ResMut<Quality>) {
    if let Some(chosen) = chosen() {
        quality.set_if_neq(chosen);
    }
}

/// While the menu (`web/menu.js`) is open, time stops and the gamepad is the menu's. The keyboard
/// is already: the browser gives it to the menu.
fn stand_still(
    mut time: ResMut<Time<Virtual>>,
    mut pads: Query<&mut Gamepad>,
    mut stopped: Local<bool>,
) {
    let open = page::menu();
    if open {
        for mut pad in &mut pads {
            pad.digital_mut().reset_all();
            *pad.analog_mut() = default();
        }
        // Photo mode may have stopped it before, and then it stays so afterwards.
        if !time.is_paused() {
            time.pause();
            *stopped = true;
        }
    } else if *stopped {
        time.unpause();
        *stopped = false;
    }
}

fn chosen() -> Option<Quality> {
    Quality::ALL.get(page::quality()?).copied()
}

#[cfg(target_arch = "wasm32")]
mod page {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = longDetourQuality)]
        fn long_detour_quality() -> usize;
        #[wasm_bindgen(js_name = longDetourMenu)]
        pub fn menu() -> bool;
    }
    pub fn quality() -> Option<usize> {
        Some(long_detour_quality())
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod page {
    pub fn quality() -> Option<usize> {
        None
    }
    pub fn menu() -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_has_its_name() {
        for one in Quality::ALL {
            assert_eq!(
                Quality::named(&format!("{one:?}").to_lowercase()),
                Some(one)
            );
        }
        assert_eq!(Quality::named("best"), None);
    }

    #[test]
    fn a_higher_one_never_has_less() {
        for pair in Quality::ALL.windows(2) {
            let [less, more] = [pair[0].has(), pair[1].has()];
            assert!(less.shadows <= more.shadows && less.maps <= more.maps);
            assert!(less.shaded <= more.shaded && less.branches <= more.branches);
            assert!(less.grass <= more.grass && less.mirror <= more.mirror);
            assert!(less.wet_mirrors <= more.wet_mirrors);
            // A tree with branches casts a shadow, so it has to stand within the map.
            assert!(less.branches * 53.0 < less.shaded && more.branches * 53.0 < more.shaded);
        }
    }
}
