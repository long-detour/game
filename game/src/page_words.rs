//! In the browser the page writes the game's words, over the picture (`web/words.js`): with all the
//! pixels the screen has, while the picture has fewer and is stretched. Bevy still lays them out, so
//! whatever is made of `Text` and `BackgroundColor` gets there by itself. Images and borders don't.

use bevy::{
    camera::visibility::VisibilitySystems,
    prelude::*,
    text::{DEFAULT_FONT_DATA, EmSize},
    ui::{ComputedStackIndex, UiGlobalTransform, UiSystems},
};
use std::collections::HashMap;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = longDetourLetters)]
    fn letters(font: &[u8]);
    /// Writes them, or writes them anew. What's in `place`: see `Written`.
    #[wasm_bindgen(js_name = longDetourWrite)]
    fn write(which: u32, words: &str, place: &[f32]);
    #[wasm_bindgen(js_name = longDetourWipe)]
    fn wipe(which: u32);
}

pub struct PageWordsPlugin;

impl Plugin for PageWordsPlugin {
    fn build(&self, app: &mut App) {
        letters(DEFAULT_FONT_DATA);
        app.add_systems(
            PostUpdate,
            tell.after(UiSystems::Stack)
                .after(UiSystems::PostLayout)
                .after(VisibilitySystems::VisibilityPropagate),
        );
    }
}

/// What the page has: the words, and left, top, width, height, how round the corners are, the size
/// of the letters and how far their shadow falls, all in heights of the window; what's above what;
/// whether they're centred; then their colour, the shadow's and that of the ground, 0 to 1 each; and how
/// far the words stay from both sides.
type Written = (String, [f32; 22]);

type Shown = (
    Entity,
    (
        &'static ComputedNode,
        &'static UiGlobalTransform,
        &'static ComputedStackIndex,
    ),
    &'static InheritedVisibility,
    Option<&'static BackgroundColor>,
    Option<(
        &'static Text,
        &'static EmSize,
        &'static TextColor,
        &'static TextLayout,
        Option<&'static TextShadow>,
    )>,
);

fn tell(
    window: Single<&Window>,
    scale: Res<UiScale>,
    shown: Query<Shown, Or<(With<Text>, With<BackgroundColor>)>>,
    mut there: Local<HashMap<Entity, Written>>,
) {
    let high = window.physical_height() as f32;
    if high < 1.0 {
        return;
    }
    let mut seen = Vec::new();
    for (entity, (node, at, above), visible, ground, text) in &shown {
        let ground = ground.map_or(Srgba::NONE, |ground| dark(ground.0.to_srgba()));
        let words = text.map_or("", |(text, ..)| text.0.as_str());
        if !visible.get() || node.is_empty() || (words.is_empty() && ground.alpha == 0.0) {
            continue;
        }
        seen.push(entity);
        let corner = (at.translation - node.size / 2.0) / high;
        let size = node.size / high;
        let mut place = [0.0; 22];
        place[..5].copy_from_slice(&[
            corner.x,
            corner.y,
            size.x,
            size.y,
            node.border_radius.top_left.x / high,
        ]);
        place[7] = above.0 as f32;
        place[17..21].copy_from_slice(&ground.to_f32_array());
        place[21] = node.padding.min_inset.x / high;
        if let Some((_, letters, colour, layout, shadow)) = text {
            let pixels = scale.0 * window.scale_factor() / high;
            place[5] = letters.0 * pixels;
            place[8] = f32::from(u8::from(layout.justify == Justify::Center));
            place[9..13].copy_from_slice(&colour.0.to_srgba().to_f32_array());
            if let Some(shadow) = shadow {
                place[6] = shadow.offset.x * pixels;
                place[13..17].copy_from_slice(&shadow.color.to_srgba().to_f32_array());
            }
        }
        // Only what's new: this runs in every frame.
        let was = there.get(&entity);
        if was.is_none_or(|(old, where_)| old != words || *where_ != place) {
            write(entity.index_u32(), words, &place);
            there.insert(entity, (words.into(), place));
        }
    }
    there.retain(|entity, _| {
        let stays = seen.contains(entity);
        // Another may have got its number in this very frame.
        if !stays && seen.iter().all(|new| new.index() != entity.index()) {
            wipe(entity.index_u32());
        }
        stays
    });
}

/// The same ground on the page. A browser mixes colours as they're written down and Bevy mixes light,
/// which leaves more of what's behind something dark.
fn dark(colour: Srgba) -> Srgba {
    let through = (1.0 - colour.alpha).max(0.0).powf(1.0 / 2.2);
    let light = colour.red.max(colour.green).max(colour.blue);
    colour.with_alpha(if light < 0.3 {
        1.0 - through
    } else {
        colour.alpha
    })
}
