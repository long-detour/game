//! What somebody says, written over the sky until it can be read.

use crate::hud;
use bevy::prelude::*;

/// Seconds it stays.
const READS: f32 = 6.0;

#[derive(Resource, Default)]
pub struct Talk {
    new: Option<String>,
    left: f32,
}

impl Talk {
    /// The last one to speak is read.
    pub fn say(&mut self, words: String) {
        self.new = Some(words);
    }
}

#[derive(Component)]
pub struct Speech;

pub fn spawn(mut commands: Commands) {
    commands
        .spawn((
            Speech,
            Node {
                position_type: PositionType::Absolute,
                left: percent(18),
                right: percent(18),
                top: percent(9),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Visibility::Hidden,
        ))
        .with_child(hud::note(""));
}

pub fn speak(
    mut talk: ResMut<Talk>,
    time: Res<Time<Virtual>>,
    speech: Single<(&mut Visibility, &Children), With<Speech>>,
    mut keys: Single<&mut hud::Help>,
    mut texts: Query<&mut Text>,
) {
    // Photo mode has put all words away.
    if time.is_paused() {
        return;
    }
    let (mut seen, children) = speech.into_inner();
    talk.left -= time.delta_secs();
    if let Some(words) = talk.new.take() {
        talk.left = READS;
        keys.off = true;
        if let Ok(mut text) = texts.get_mut(children[0]) {
            text.0 = words;
        }
    }
    seen.set_if_neq(if talk.left > 0.0 {
        Visibility::Visible
    } else {
        Visibility::Hidden
    });
}
