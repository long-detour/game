//! Race yourself. Every mile driven from its start to its end has a time, and the best drive comes
//! back as a see-through car. T: this mile again, from its start. G: without the ghost.
//!
//! What counts as a mile is in `run.rs`. The browser keeps the best ones, see `web/keep.js`.

mod run;

use self::run::{Now, Race, Run, shape};
use crate::{
    camera::MainCamera,
    car_body::Parts,
    drive::{Drive, DriveSet},
    hud,
    look::leaves_out,
    replay::Tape,
    shot::Shot,
    touch,
    traffic::Others,
    world::TheRoad,
};
use ::traffic::Traffic;
use bevy::prelude::*;
use road::MILE;

pub struct GhostPlugin;

impl Plugin for GhostPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Bests>()
            .add_systems(Startup, spawn)
            .add_systems(PostStartup, remember)
            .add_systems(Update, press.before(DriveSet))
            .add_systems(Update, (time, haunt, say).chain().after(DriveSet));
    }
}

/// Seconds that a result stays there.
const SHOWN: f32 = 7.0;
/// Metres to the first car in front when a mile begins again.
const CLEAR: f32 = 400.0;

#[derive(Resource, Default)]
struct Bests {
    /// Of each different mile.
    runs: Vec<Option<Run>>,
    race: Race,
    off: bool,
    /// The mile that has just been driven, what there is to say of it, and for how long still.
    result: Option<(i64, String, f32)>,
}

impl Bests {
    fn best(&self, mile: i64) -> Option<&Run> {
        let i = mile.rem_euclid(self.runs.len().max(1) as i64) as usize;
        self.runs.get(i)?.as_ref()
    }

    /// The best drive of the mile you're in, and how long you've been in it.
    fn rival(&self, clock: f64) -> Option<(i64, &Run, f32)> {
        let going = self.race.going.as_ref().filter(|_| !self.off)?;
        Some((going.mile, self.best(going.mile)?, going.time(clock)))
    }
}

fn remember(road: Res<TheRoad>, mut bests: ResMut<Bests>) {
    let kept = |i| Run::read(&kept(&road.0.placed(i).mile.name), shape(&road.0, i));
    bests.runs = (0..road.0.len() as i64).map(kept).collect();
}

fn press(
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<&Gamepad>,
    time: Res<Time<Virtual>>,
    road: Res<TheRoad>,
    (mut tape, mut drive, mut others): (ResMut<Tape>, ResMut<Drive>, ResMut<Others>),
    mut bests: ResMut<Bests>,
) {
    tape.restarted = false;
    if time.is_paused() || tape.plays() {
        return;
    }
    if keys.just_pressed(KeyCode::KeyG) {
        bests.off = !bests.off;
    }
    let again = keys.just_pressed(KeyCode::KeyT)
        || pads
            .iter()
            .any(|pad| pad.just_pressed(GamepadButton::DPadDown));
    if !again {
        return;
    }
    // Who has just finished one means that one.
    let mile = match bests.result.take() {
        Some((mile, ..)) => mile,
        None => road.0.index_at(drive.s),
    };
    let start = mile as f32 * MILE + 3.0;
    drive.back_to(start, &road);
    tape.forget();
    tape.restarted = true;
    // The same traffic every time, so that every try is as hard. Another life, for what is drawn.
    others.0 = Traffic::new(&road.0, start, CLEAR, 11);
    for other in &mut others.0.others {
        other.life ^= drive.life << 20;
    }
}

fn time(
    drive: Res<Drive>,
    tape: Res<Tape>,
    road: Res<TheRoad>,
    time: Res<Time>,
    mut bests: ResMut<Bests>,
) {
    let bests = &mut *bests;
    if let Some((.., left)) = &mut bests.result {
        *left -= time.delta_secs();
        if *left < 0.0 {
            bests.result = None;
        }
    }
    let car = &drive.car;
    let (pos, rot) = car.model();
    let (s, lateral) = road.0.nearest(car.pos.x, car.pos.z);
    let now = Now {
        clock: tape.clock(),
        s,
        lateral,
        speed: car.speed().abs(),
        life: drive.life,
        yours: !drive.driver.drives() && !tape.plays() && !drive.empty,
        pos,
        rot,
    };
    let Some((mile, run)) = bests.race.watch(&now, &road.0) else {
        return;
    };
    let name = &road.0.placed(mile).mile.name;
    let best = bests.best(mile).map(|best| best.seconds);
    // What the key is called, or the button on a touch screen.
    let again = if touch::here() { "Again" } else { "T  again" };
    let words = match best.map(|best| run.seconds - best) {
        None => format!("{again}, against yourself"),
        Some(more) if more < 0.0 => format!("{:.2} s faster than ever before", -more),
        Some(more) => format!("{more:.2} s behind your best    {again}"),
    };
    bests.result = Some((
        mile,
        format!("{name}: {:.2} s\n{words}", run.seconds),
        SHOWN,
    ));
    if best.is_none_or(|best| run.seconds < best) {
        keep(name, &run.write(shape(&road.0, mile)));
        let i = mile.rem_euclid(bests.runs.len() as i64) as usize;
        bests.runs[i] = Some(run);
    }
}

#[derive(Component)]
struct Ghost;

/// What's said of the mile that has just been driven.
#[derive(Component)]
struct Outcome;
/// How far ahead of the ghost you are.
#[derive(Component)]
struct Gap;

fn spawn(mut commands: Commands) {
    commands.spawn((Ghost, Transform::default(), Visibility::Hidden));
    let above = Node {
        position_type: PositionType::Absolute,
        left: px(0),
        right: px(0),
        top: percent(16),
        justify_content: JustifyContent::Center,
        ..default()
    };
    commands
        .spawn((Visibility::Hidden, above))
        .with_child((Outcome, hud::note("")));
    commands
        .spawn((
            Visibility::Hidden,
            Node {
                position_type: PositionType::Absolute,
                left: px(36),
                bottom: px(34),
                ..default()
            },
        ))
        .with_child((Gap, hud::note("")));
}

type Shape = (
    Entity,
    &'static mut Transform,
    &'static mut Visibility,
    Has<Mesh3d>,
);

/// Puts the ghost where you were then. It's clearer the farther away it is: near you it would be in
/// the way.
fn haunt(
    mut commands: Commands,
    (drive, tape, road): (Res<Drive>, Res<Tape>, Res<TheRoad>),
    bests: Res<Bests>,
    (shot, mut always): (Option<Res<Shot>>, Local<Option<Option<f32>>>),
    parts: Res<Parts>,
    mut plain: ResMut<Assets<StandardMaterial>>,
    (ghost, camera): (
        Single<Shape, With<Ghost>>,
        Single<&GlobalTransform, With<MainCamera>>,
    ),
) {
    let (entity, mut at, mut visible, dressed) = ghost.into_inner();
    if !dressed {
        commands.entity(entity).insert(parts.ghost());
    }
    // For measuring: `?try=ghost` has one right ahead all the time, whoever drives.
    let always = *always.get_or_insert_with(|| leaves_out("ghost").then_some(14.0));
    let place = match shot.and_then(|shot| shot.ghost).or(always) {
        Some(ahead) => {
            let f = road.0.at(drive.s + ahead);
            let place = Transform::from_translation(f.pos + f.right * f.half_width * 0.5);
            Some(place.looking_to(f.fwd, f.up))
        }
        None => bests
            .rival(drive.drawn(tape.clock()))
            .and_then(|(mile, run, t)| {
                let (pos, rot) = run.at(t)?;
                Some(
                    Transform::from_translation(pos + road.0.placed(mile).origin)
                        .with_rotation(rot),
                )
            }),
    };
    let Some(place) = place else {
        visible.set_if_neq(Visibility::Hidden);
        return;
    };
    *at = place;
    let far = |from: Vec3| place.translation.distance(from);
    let near = far(drive.car.pos).min(far(camera.translation()));
    let clear = parts.fade_ghost(&mut plain, near);
    visible.set_if_neq(if clear {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
}

/// The gap only twice a second: nobody reads faster, and new words cost something.
fn say(
    (drive, tape): (Res<Drive>, Res<Tape>),
    bests: Res<Bests>,
    mut words: Query<(&mut Text, &ChildOf, Has<Gap>), Or<(With<Gap>, With<Outcome>)>>,
    mut seen: Query<&mut Visibility>,
    mut said: Local<Option<(i64, String)>>,
) {
    let clock = tape.clock();
    let half = (clock * 2.0) as i64;
    let gap = bests.rival(clock).filter(|rival| rival.2 > 3.0);
    match gap {
        None => *said = None,
        Some((mile, run, t)) if said.as_ref().is_none_or(|said| said.0 != half) => {
            let more = t - run.when(drive.s - mile as f32 * MILE);
            let way = if more > 0.0 { "behind" } else { "ahead" };
            *said = Some((half, format!("{:.1} s {way}", more.abs())));
        }
        Some(_) => {}
    }
    let result = bests.result.as_ref().map(|result| &result.1);
    for (mut text, parent, is_gap) in &mut words {
        // The result says it better.
        let new = if is_gap {
            said.as_ref()
                .map(|said| &said.1)
                .filter(|_| result.is_none())
        } else {
            result
        };
        if let Some(new) = new
            && text.0 != *new
        {
            text.0.clone_from(new);
        }
        if let Ok(mut visible) = seen.get_mut(parent.parent()) {
            visible.set_if_neq(if new.is_some() {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        }
    }
}

/// What the browser has kept under this name; nothing if it hasn't.
#[cfg(target_arch = "wasm32")]
fn kept(name: &str) -> String {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = longDetourKept)]
        fn long_detour_kept(name: &str) -> String;
    }
    long_detour_kept(name)
}

#[cfg(target_arch = "wasm32")]
fn keep(name: &str, text: &str) {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = longDetourKeep)]
        fn long_detour_keep(name: &str, text: &str);
    }
    long_detour_keep(name, text);
}

/// In a window of its own it forgets them at the end.
#[cfg(not(target_arch = "wasm32"))]
fn kept(_: &str) -> String {
    String::new()
}

#[cfg(not(target_arch = "wasm32"))]
fn keep(_: &str, _: &str) {}
