//! What's on the glass: speed and gear, and the keys until you've driven off.

use crate::{
    drive::{Drive, DriveSet},
    touch,
};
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
/// The keys. They go when you've driven off, or when somebody speaks.
#[derive(Component)]
pub struct Help {
    pub off: bool,
}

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

const KEYS: &str = "W A S D or arrows to drive    Space handbrake    R back on the road, in a whole car\nP photo mode    C view    F get out and walk    E Q radio    H horn    N night    M sound\nT this mile again, against yourself    G without the ghost    O settings";
const THUMBS: &str = "Your left thumb steers: put it down anywhere and move it to the side\nYour right thumb has the pedals and the handbrake";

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
        });
    commands
        .spawn((
            Help { off: false },
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                // Over the sky: lower down it lies across the car.
                top: percent(7),
                justify_content: JustifyContent::Center,
                ..default()
            },
        ))
        .with_child(note(if touch::here() { THUMBS } else { KEYS }));
}

fn update(
    drive: Res<Drive>,
    mut speed: Single<&mut Text, (With<Speed>, Without<Gear>)>,
    mut gear: Single<&mut Text, (With<Gear>, Without<Speed>)>,
    help: Single<(&mut Help, &mut Visibility)>,
    window: Query<&Window>,
) {
    let write = |text: &mut Text, new: String| {
        if text.0 != new {
            text.0 = new;
        }
    };
    let car = &drive.car;
    write(&mut speed, format!("{:.0}", car.speed().abs() * 3.6));
    write(
        &mut gear,
        if car.gear < 0 {
            "R".into()
        } else {
            car.gear.to_string()
        },
    );
    // A phone held upright only asks to be turned: see `web/touch.js`.
    let upright = touch::here() && window.single().is_ok_and(|w| w.width() < w.height());
    let (mut help, mut seen) = help.into_inner();
    let show = !upright && !help.off;
    help.off |= car.speed().abs() > 8.0 || drive.empty;
    seen.set_if_neq(if show {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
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
