//! The car's radio: E or the d-pad's right finds the next station, Q or its left turns it off.
//! `crates/sound` makes the music.

use bevy::{input::gamepad::Gamepad, prelude::*};
use sound::STATIONS;

pub struct RadioPlugin;

impl Plugin for RadioPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Radio>()
            .add_systems(Startup, spawn)
            .add_systems(Update, (turn, show).chain());
    }
}

#[derive(Resource, Default)]
pub struct Radio {
    /// 0 is off; the stations count from 1.
    pub station: usize,
    /// Seconds its display stays lit.
    shown: f32,
}

#[derive(Component)]
struct Display;
#[derive(Component)]
struct Name;

const AMBER: Color = Color::srgb(1.0, 0.70, 0.30);
const SECONDS: f32 = 4.0;

fn turn(keys: Res<ButtonInput<KeyCode>>, pads: Query<&Gamepad>, mut radio: ResMut<Radio>) {
    let pad = |button| pads.iter().any(|pad| pad.just_pressed(button));
    let next = keys.just_pressed(KeyCode::KeyE) || pad(GamepadButton::DPadRight);
    let off = keys.just_pressed(KeyCode::KeyQ) || pad(GamepadButton::DPadLeft);
    if next {
        radio.station = radio.station % STATIONS.len() + 1;
    } else if off && radio.station > 0 {
        radio.station = 0;
    } else {
        return;
    }
    radio.shown = SECONDS;
    play(radio.station as u32);
}

fn spawn(mut commands: Commands) {
    commands
        .spawn((
            Display,
            Visibility::Hidden,
            Node {
                position_type: PositionType::Absolute,
                left: px(36),
                bottom: px(34),
                padding: UiRect::axes(px(18), px(10)),
                border_radius: BorderRadius::all(px(6)),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.03, 0.02, 0.72)),
        ))
        .with_child((
            Name,
            Text::default(),
            TextFont {
                font_size: FontSize::Px(24.0),
                ..default()
            },
            TextColor(AMBER),
        ))
        .with_child((
            Text::new("radio by brisk-sage-99"),
            TextFont {
                font_size: FontSize::Px(13.0),
                ..default()
            },
            TextColor(AMBER.with_alpha(0.6)),
        ));
}

fn show(
    time: Res<Time>,
    mut radio: ResMut<Radio>,
    mut display: Single<&mut Visibility, With<Display>>,
    mut name: Single<&mut Text, With<Name>>,
) {
    if radio.shown <= 0.0 {
        return;
    }
    radio.shown -= time.delta_secs();
    let wanted = match radio.station {
        0 => "Radio off",
        n => STATIONS[n - 1].name,
    };
    if name.0 != wanted {
        name.0 = wanted.into();
    }
    display.set_if_neq(if radio.shown > 0.0 {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
}

#[cfg(target_arch = "wasm32")]
fn play(station: u32) {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = longDetourRadio)]
        fn long_detour_radio(station: u32);
    }
    long_detour_radio(station);
}

#[cfg(not(target_arch = "wasm32"))]
fn play(_: u32) {}
