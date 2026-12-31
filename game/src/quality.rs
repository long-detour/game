//! How much the picture may cost: `low` for phones and old laptops, `normal` for an ordinary laptop
//! at 60 frames a second, `high` and `ultra` for what a strong graphics card can do beyond that.
//! What each of them has is in `Quality::has`, and nowhere else.

use crate::shot::Shot;
use bevy::prelude::*;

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
    /// Pixels along each side of the sun's shadow map.
    pub shadows: usize,
    /// How large the image is that the lake mirrors its shore from, as a part of the window's width
    /// and height. 0: it mirrors only the sky.
    pub mirror: f32,
}

impl Quality {
    pub const ALL: [Self; 4] = [Self::Low, Self::Normal, Self::High, Self::Ultra];

    pub fn has(self) -> Has {
        match self {
            Self::Low => Has {
                shadows: 2048,
                mirror: 0.0,
            },
            Self::Normal => Has {
                shadows: 4096,
                mirror: 0.0,
            },
            Self::High => Has {
                shadows: 4096,
                mirror: 0.5,
            },
            Self::Ultra => Has {
                shadows: 8192,
                mirror: 1.0,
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
            .add_systems(First, listen.run_if(not(resource_exists::<Shot>)));
    }
}

/// The page has the menu, and remembers what was chosen: `web/quality.js`.
fn listen(mut quality: ResMut<Quality>) {
    if let Some(chosen) = chosen() {
        quality.set_if_neq(chosen);
    }
}

#[cfg(target_arch = "wasm32")]
fn chosen() -> Option<Quality> {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = longDetourQuality)]
        fn long_detour_quality() -> usize;
    }
    Quality::ALL.get(long_detour_quality()).copied()
}

#[cfg(not(target_arch = "wasm32"))]
fn chosen() -> Option<Quality> {
    None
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
            assert!(pair[0].has().shadows <= pair[1].has().shadows);
            assert!(pair[0].has().mirror <= pair[1].has().mirror);
        }
    }
}
