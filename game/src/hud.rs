//! What's on the glass: speed and gear. The keys are in the menu (`web/front.js`).

use crate::drive::{Drive, DriveSet};
use bevy::prelude::*;

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (spawn, letters))
            .add_systems(Update, (fit, (update, dial).after(DriveSet)));
    }
}

/// The speed and the gear.
#[derive(Component)]
struct Dial;
#[derive(Component)]
struct Speed;
#[derive(Component)]
struct Gear;
/// The line under them: how much boost is left.
#[derive(Component)]
struct Boost;

/// The same part of the picture whatever the window: on a small one, and when the page draws fewer
/// pixels to keep its pace (`web/pace.js`).
fn fit(window: Query<&Window>, mut scale: ResMut<UiScale>) {
    if let Ok(window) = window.single() {
        let fit = (window.height() / 800.0)
            .min(window.width() / 1100.0)
            .clamp(0.25, 3.0);
        if scale.0 != fit {
            scale.0 = fit;
        }
    }
}

const SHADOW: TextShadow = TextShadow {
    offset: Vec2::splat(1.5),
    color: Color::srgba(0.0, 0.0, 0.0, 0.5),
};
const PALE: Color = Color::srgba(1.0, 0.96, 0.90, 0.92);

/// Words on a dark ground.
pub fn note(words: &str) -> impl Bundle {
    (
        Node {
            padding: UiRect::axes(px(18), px(8)),
            border_radius: BorderRadius::all(px(8)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.05, 0.04, 0.04, 0.55)),
        Text::new(words),
        TextFont {
            font_size: FontSize::Px(18.0),
            ..default()
        },
        TextColor(PALE),
        TextLayout::justify(Justify::Center),
        SHADOW,
    )
}

fn spawn(mut commands: Commands) {
    commands
        .spawn((
            Dial,
            Node {
                position_type: PositionType::Absolute,
                right: px(36),
                bottom: px(26),
                align_items: AlignItems::Baseline,
                column_gap: px(8),
                ..default()
            },
        ))
        .with_children(|row| {
            let text = |size: f32, text: &str| {
                (
                    Text::new(text),
                    TextFont {
                        font_size: FontSize::Px(size),
                        ..default()
                    },
                    TextColor(PALE),
                    SHADOW,
                )
            };
            row.spawn((text(20.0, "1"), Gear));
            row.spawn((text(54.0, "0"), Speed));
            row.spawn(text(18.0, "km/h"));
            row.spawn((
                Boost,
                Node {
                    position_type: PositionType::Absolute,
                    right: px(0),
                    bottom: px(-6),
                    height: px(4),
                    width: percent(100),
                    border_radius: BorderRadius::all(px(2)),
                    ..default()
                },
                BackgroundColor(PALE),
            ));
        });
}

fn update(
    drive: Res<Drive>,
    mut speed: Single<&mut Text, (With<Speed>, Without<Gear>)>,
    mut gear: Single<&mut Text, (With<Gear>, Without<Speed>)>,
    mut boost: Single<&mut Node, With<Boost>>,
) {
    let write = |text: &mut Text, new: String| {
        if text.0 != new {
            text.0 = new;
        }
    };
    let car = &drive.car;
    let left = percent((car.boost * 100.0).round());
    if boost.width != left {
        boost.width = left;
    }
    // However it points: sliding sideways, it's as fast as before.
    write(&mut speed, format!("{:.0}", car.vel.length() * 3.6));
    write(
        &mut gear,
        if car.gear < 0 {
            "R".into()
        } else {
            car.gear.to_string()
        },
    );
}

/// Everything that's written while one drives, once, where nobody sees it. The letters are kept in one
/// picture, and a letter it hasn't had yet sends all of that to the graphics card again: a megabyte
/// for every new digit of the speed.
fn letters(mut commands: Commands) {
    let all: String = (' '..='~').chain(['é']).collect();
    for (size, text) in [
        (54.0, "0123456789"),
        (20.0, "R0123456789"),
        (18.0, &all),
        (24.0, &all),
    ] {
        commands.spawn((
            Text::new(text),
            TextFont {
                font_size: FontSize::Px(size),
                ..default()
            },
            Node {
                position_type: PositionType::Absolute,
                ..default()
            },
            Visibility::Hidden,
        ));
    }
}

/// On foot there's nothing to read. Only when that changes, as photo mode hides it as well.
fn dial(drive: Res<Drive>, mut dial: Single<&mut Visibility, With<Dial>>, mut empty: Local<bool>) {
    if *empty != drive.empty {
        *empty = drive.empty;
        **dial = if drive.empty {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
    }
}
