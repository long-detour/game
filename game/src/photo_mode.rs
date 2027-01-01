//! Photo mode: P stops time. Move round the car, zoom, change the hour and the weather, and Enter
//! saves the picture. By silver-cocoa-53.

use crate::{
    camera::{Fixed, MainCamera},
    drive::Drive,
    front::Front,
    look::{Weather, WeatherSet},
    touch,
    world::TheRoad,
};
use bevy::{
    ecs::system::SystemParam,
    input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll},
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
    time::Real,
};

pub struct PhotoModePlugin;

impl Plugin for PhotoModePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Photo>()
            .add_systems(Startup, spawn)
            .add_systems(
                Update,
                (toggle, steer, snap, frame, words)
                    .chain()
                    .after(crate::camera::CameraSet),
            )
            .add_systems(PostUpdate, (light, clear).before(WeatherSet));
    }
}

/// How the picture is framed while time stands still.
#[derive(Resource, Default)]
struct Photo {
    on: bool,
    /// Round the car and up, in radians; metres away; degrees of view.
    round: f32,
    up: f32,
    far: f32,
    lens: f32,
    /// How far each goes on by itself after a key is let go.
    drift: Vec2,
    /// The weather when time stopped, and what was made of it since.
    found: Weather,
    weather: Weather,
    /// Frames until the words come back after a picture; it's taken when 2 are left.
    taking: u32,
    /// Seconds "Saved" stays.
    saved: f32,
    plain: bool,
    count: u32,
}

#[derive(Component)]
struct Words;
#[derive(Component)]
struct Title;

const KEYS: [(&str, &str); 8] = [
    ("Drag, or W A S D", "move round the car"),
    ("Wheel, or Z X", "nearer, further"),
    ("1 2", "earlier, later"),
    ("3 4", "fair, stormy"),
    ("5 6", "long lens, wide lens"),
    ("F", "hide these words"),
    ("Enter", "save the picture"),
    ("P", "drive on"),
];

/// Words this many pixels tall, and this bright.
fn line(text: &str, size: f32, bright: f32) -> impl Bundle + use<> {
    let shadow = TextShadow {
        offset: Vec2::splat(1.5),
        color: Color::srgba(0.0, 0.0, 0.0, 0.6),
    };
    (
        Text::new(text),
        TextFont {
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(Color::srgba(1.0, 0.96, 0.90, bright)),
        shadow,
    )
}

fn spawn(mut commands: Commands) {
    commands
        .spawn((
            Words,
            Visibility::Hidden,
            Node {
                position_type: PositionType::Absolute,
                left: px(28),
                top: px(24),
                flex_direction: FlexDirection::Column,
                row_gap: px(3),
                padding: UiRect::axes(px(16), px(12)),
                border_radius: BorderRadius::all(px(8)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.04, 0.03, 0.05, 0.66)),
        ))
        .with_children(|list| {
            list.spawn((line("Photo mode", 24.0, 0.95), Title));
            for (keys, what) in KEYS {
                list.spawn(Node {
                    column_gap: px(14),
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((
                        line(keys, 16.0, 0.95),
                        Node {
                            width: px(190),
                            ..default()
                        },
                    ));
                    row.spawn(line(what, 16.0, 0.75));
                });
            }
            list.spawn(line("photo mode by silver-cocoa-53", 12.0, 0.5));
        });
}

/// Keys, mouse and gamepads.
#[derive(SystemParam)]
struct Controls<'w, 's> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    pads: Query<'w, 's, &'static Gamepad>,
    buttons: Res<'w, ButtonInput<MouseButton>>,
    mouse: Res<'w, AccumulatedMouseMotion>,
    wheel: Res<'w, AccumulatedMouseScroll>,
}

impl Controls<'_, '_> {
    /// Whether one of these was pressed just now.
    fn pressed(&self, keys: &[KeyCode], button: GamepadButton) -> bool {
        self.keys.any_just_pressed(keys.iter().copied())
            || self.pads.iter().any(|pad| pad.just_pressed(button))
    }

    /// 1 while one of these is held down, or 0.
    fn held(&self, keys: &[KeyCode]) -> f32 {
        f32::from(u8::from(self.keys.any_pressed(keys.iter().copied())))
    }
}

/// The middle of the car, which the picture turns round.
fn middle(drive: &Drive) -> Vec3 {
    drive.pose().translation + Vec3::Y * 0.65
}

fn toggle(
    mut commands: Commands,
    controls: Controls,
    drive: Res<Drive>,
    mut weather: ResMut<Weather>,
    mut time: ResMut<Time<Virtual>>,
    mut photo: ResMut<Photo>,
    camera: Single<(Entity, &Transform, &Projection), With<MainCamera>>,
) {
    if !controls.pressed(&[KeyCode::KeyP], GamepadButton::Select) {
        return;
    }
    let (camera, place, lens) = *camera;
    if photo.on {
        photo.on = false;
        touch::photo(false);
        *weather = photo.found;
        time.unpause();
        commands.entity(camera).remove::<Fixed>();
        return;
    }
    time.pause();
    commands.entity(camera).insert(Fixed);
    touch::photo(true);
    // Begin near what's on the screen.
    let from = place.translation - middle(&drive);
    let far = from.length().clamp(NEAREST, FURTHEST);
    *photo = Photo {
        on: true,
        round: from.x.atan2(from.z),
        up: (from.y / far).clamp(-1.0, 1.0).asin(),
        far,
        lens: match lens {
            Projection::Perspective(lens) => lens.fov.to_degrees(),
            _ => 50.0,
        },
        found: *weather,
        weather: *weather,
        count: photo.count,
        ..default()
    };
}

const NEAREST: f32 = 2.4;
const FURTHEST: f32 = 30.0;

/// Moves round the car, and changes the hour and the weather.
fn steer(controls: Controls, time: Res<Time<Real>>, mut photo: ResMut<Photo>) {
    if !photo.on {
        return;
    }
    use KeyCode::*;
    let dt = time.delta_secs().min(0.1);
    let held = |some: &[KeyCode]| controls.held(some);
    let mut turn = Vec2::new(
        held(&[KeyD, ArrowRight]) - held(&[KeyA, ArrowLeft]),
        held(&[KeyW, ArrowUp]) - held(&[KeyS, ArrowDown]),
    );
    let mut nearer = held(&[KeyZ]) - held(&[KeyX]);
    for pad in &controls.pads {
        turn += pad.left_stick();
        nearer += pad.right_stick().y;
    }
    // It starts and stops softly.
    let ease = 1.0 - (-dt / 0.09).exp();
    photo.drift = photo.drift.lerp(turn.clamp_length_max(1.0), ease);
    photo.round += photo.drift.x * 1.3 * dt;
    photo.up += photo.drift.y * 0.8 * dt;
    if controls.buttons.pressed(MouseButton::Left) {
        photo.round -= controls.mouse.delta.x * 0.005;
        photo.up += controls.mouse.delta.y * 0.004;
    }
    // A thumb turns your head on foot; here it pulls the picture along, so the other way.
    photo.round += touch::look_left() * 0.8;
    photo.up -= touch::look_up() * 0.65;
    photo.up = photo.up.clamp(-0.25, 1.45);
    let scroll = controls.wheel.delta.y.clamp(-3.0, 3.0) * 0.08;
    photo.far = (photo.far * (-(nearer * 1.2 * dt + scroll)).exp()).clamp(NEAREST, FURTHEST);
    photo.lens =
        (photo.lens * ((held(&[Digit6]) - held(&[Digit5])) * 0.7 * dt).exp()).clamp(12.0, 80.0);
    let step = |now: &mut f32, less, more| {
        *now = (*now + (held(&[more]) - held(&[less])) * 0.35 * dt).clamp(0.0, 1.0);
    };
    let mut weather = photo.weather;
    step(&mut weather.night, Digit1, Digit2);
    let before = weather.cloud;
    step(&mut weather.cloud, Digit3, Digit4);
    // The road gets wet as it clouds over, and dries as it clears.
    weather.wet = (weather.wet + (weather.cloud - before) * 1.2).clamp(0.0, 1.0);
    photo.weather = weather;
}

/// Hides the words, and saves the picture.
fn snap(
    mut commands: Commands,
    controls: Controls,
    time: Res<Time<Real>>,
    mut photo: ResMut<Photo>,
) {
    if !photo.on {
        return;
    }
    if controls.keys.just_pressed(KeyCode::KeyF) {
        photo.plain = !photo.plain;
    }
    photo.saved = (photo.saved - time.delta_secs().min(0.1)).max(0.0);
    let take = controls.pressed(
        &[KeyCode::Enter, KeyCode::NumpadEnter],
        GamepadButton::South,
    );
    if take && photo.taking == 0 {
        // The words go first, so that they aren't in it.
        photo.taking = 4;
    } else if photo.taking > 0 {
        photo.taking -= 1;
        if photo.taking == 2 {
            photo.count += 1;
            let name = format!("long-detour-{}.png", photo.count);
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(name));
            photo.saved = 2.5;
        }
    }
}

/// Puts the camera where the picture is taken from.
fn frame(
    photo: Res<Photo>,
    drive: Res<Drive>,
    road: Res<TheRoad>,
    camera: Single<(&mut Transform, &mut Projection), With<MainCamera>>,
) {
    if !photo.on {
        return;
    }
    let (mut place, mut lens) = camera.into_inner();
    let about = middle(&drive);
    let (sin, cos) = photo.up.sin_cos();
    let mut eye =
        about + Vec3::new(photo.round.sin() * cos, sin, photo.round.cos() * cos) * photo.far;
    eye.y = eye.y.max(road.0.height(eye.x, eye.z) + 0.25);
    *place = Transform::from_translation(eye).looking_at(about, Vec3::Y);
    if let Projection::Perspective(lens) = &mut *lens {
        lens.fov = photo.lens.to_radians();
    }
}

fn light(photo: Res<Photo>, mut weather: ResMut<Weather>) {
    if photo.on {
        *weather = photo.weather;
    }
}

fn words(
    photo: Res<Photo>,
    list: Single<&mut Visibility, With<Words>>,
    title: Single<&mut Text, With<Title>>,
) {
    // Thumbs have buttons that say what they do.
    let shown = photo.on && photo.taking == 0 && !photo.plain && !touch::here();
    list.into_inner().set_if_neq(if shown {
        Visibility::Visible
    } else {
        Visibility::Hidden
    });
    let wanted = if photo.saved > 0.0 {
        "Saved"
    } else {
        "Photo mode"
    };
    let mut title = title.into_inner();
    if title.0 != wanted {
        title.0 = wanted.into();
    }
}

/// Everybody else's words and dials go while a picture is being framed or the menu is there, and come
/// back after.
fn clear(
    (photo, front): (Res<Photo>, Res<Front>),
    mut others: Query<(Entity, &mut Visibility), (With<Node>, Without<ChildOf>, Without<Words>)>,
    mut hidden: Local<Vec<(Entity, Visibility)>>,
) {
    if photo.on || *front != Front::Driving {
        for (entity, mut now) in &mut others {
            if *now != Visibility::Hidden {
                hidden.push((entity, *now));
                *now = Visibility::Hidden;
            }
        }
    } else {
        for (entity, before) in hidden.drain(..) {
            if let Ok((_, mut now)) = others.get_mut(entity) {
                *now = before;
            }
        }
    }
}
