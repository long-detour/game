//! Hitchhikers: somebody at the roadside with their thumb out. Stop beside them and they ride along.
//! Who they are is in `hitch/people.rs`, what they do in `hitch/ride.rs`; here they're drawn, and
//! what they say is written.

mod goal;
mod people;
mod ride;

use crate::{
    drive::{Drive, DriveSet},
    greet::GreetPlugin,
    person::{
        self, CHEST, Held, Person, Pose, Skin,
        seen::{Seen, looks},
        talk::{self, Talk},
    },
    replay::Tape,
    shot::Shot,
    sound::Around,
    traffic::Others,
    visit,
    world::TheRoad,
    you::YouPlugin,
};
use bevy::prelude::*;
use goal::Seat;
use people::{PEOPLE, Somebody};
pub use ride::Hiker;
use ride::{Does, Says};

pub struct HitchPlugin;

impl Plugin for HitchPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            person::PersonPlugin,
            visit::VisitPlugin,
            GreetPlugin,
            YouPlugin,
        ))
        .init_resource::<Near>()
        .add_systems(Startup, spawn)
        .add_systems(
            Update,
            (settle, live, hold, speak)
                .chain()
                .after(DriveSet)
                .before(talk::speak),
        );
    }
}

/// The one that's near or in your car, if any.
#[derive(Resource, Default)]
pub struct Near {
    pub hiker: Option<Hiker>,
    /// Seconds, for whatever moves by itself.
    clock: f32,
}

/// The one body there is: whoever comes next puts it on.
#[derive(Resource)]
struct Figure(Person);

/// Metres: they're gone when you're this far past, and there when you're this far off.
const GONE: f32 = 220.0;
const COMING: f32 = 900.0;
/// Nobody turns up nearer than this, metres.
const AHEAD: f32 = 250.0;

fn who(hiker: &Hiker) -> &'static Somebody {
    &PEOPLE[hiker.who as usize % PEOPLE.len()]
}

fn yours(drive: &Drive) -> Seen {
    let pose = drive.pose();
    Seen {
        at: pose.translation,
        turned: pose.rotation,
        going: drive.car.vel,
    }
}

fn spawn(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, skin: Res<Skin>) {
    let body = meshes.add(person::mesh(&PEOPLE[0].clothes));
    let person = skin.person(&mut commands, body);
    commands.insert_resource(Figure(person));
}

/// Chooses who's next, once the last is far behind.
fn settle(
    mut commands: Commands,
    (drive, road, shot): (Res<Drive>, Res<TheRoad>, Option<Res<Shot>>),
    (mut near, figure): (ResMut<Near>, Res<Figure>),
    mut meshes: ResMut<Assets<Mesh>>,
    mut last: Local<Option<i32>>,
) {
    let far = near.hiker.as_ref().is_none_or(|hiker| {
        !hiker.aboard() && !(-GONE..COMING + 400.0).contains(&(hiker.s - drive.s))
    });
    if !far {
        return;
    }
    near.hiker = None;
    // Where you begin, somebody may be there already; later nobody appears before your eyes.
    let k = ride::next(drive.s, if last.is_none() { 3.0 } else { AHEAD });
    let asked = shot.and_then(|shot| shot.hitch);
    if let Some([n, does]) = asked {
        near.hiker = Hiker::for_picture(&road.0, drive.s + 5.0, n as u32, does as u32);
    } else if *last != Some(k) && ride::place(k) < drive.s + COMING {
        *last = Some(k);
        near.hiker = Hiker::waits(&road.0, k);
    }
    if let Some(hiker) = &near.hiker {
        let body = meshes.add(person::mesh(&who(hiker).clothes));
        commands.entity(figure.0.skin).insert(Mesh3d(body));
    }
}

fn live(
    (drive, others, road): (Res<Drive>, Res<Others>, Res<TheRoad>),
    (time, tape): (Res<Time>, Res<Tape>),
    mut near: ResMut<Near>,
    mut around: ResMut<Around>,
) {
    // Seeing a crash again, they sit as they sat.
    if tape.plays() {
        return;
    }
    let dt = time.delta_secs().min(0.05);
    let Near { hiker, clock } = &mut *near;
    let Some(hiker) = hiker else { return };
    *clock += dt;
    let you = yours(&drive);
    let on_foot = others.0.afoot;
    hiker.meet(&road.0, on_foot, dt);
    let water = &drive.car.water;
    hiker.float(water.under > 0.05, water.drowned());
    let before = hiker.aboard();
    hiker.live(&road.0, &you, (drive.s, drive.wreck.taken), dt);
    if hiker.at_door(before) {
        around.now.door = 0.8;
    }
    hiker.mind(&road.0, &you, dt);
    for other in &others.0.others {
        let seen = Seen {
            at: other.car.pos,
            turned: other.car.rot,
            going: other.car.vel,
        };
        hiker.mind(&road.0, &seen, dt);
    }
}

/// How they hold themselves, for what they do.
fn pose(hiker: &Hiker, you: &Seen, eyes_at: Vec3, clock: f32) -> Pose {
    let eyes = Vec3::Y * 1.6;
    let on_foot = Quat::from_rotation_y(hiker.feet.yaw);
    let (left, up) = looks(on_foot, hiker.feet.at + eyes, eyes_at);
    let far = hiker.feet.at.distance(you.at);
    let coming = you.going.dot(hiker.feet.at - you.at) > 0.0;
    let mut stands = Pose::default();
    stands.turns[CHEST] = Quat::from_rotation_x((clock * 1.7).sin() * 0.012);
    match hiker.does {
        _ if hiker.seated() > 0.0 => {
            let sits = Pose::sit();
            // At you now and then, and else out of the window.
            let glance = (clock * 0.23).sin();
            if glance > 0.75 {
                sits.look(1.0, 0.0)
            } else {
                sits.look(-0.35 + 0.3 * (clock * 0.31).sin(), 0.0)
            }
        }
        // A look up at who comes, and else into the fire.
        _ if hiker.sits() && eyes_at.distance(hiker.feet.at) < 12.0 => {
            Pose::rest(clock).look(left, up)
        }
        _ if hiker.sits() => Pose::rest(clock).look(0.25 * (clock * 0.2).sin(), -0.15),
        _ if hiker.feet.fast > 0.0 => Pose::walk(hiker.feet.step, hiker.feet.fast),
        Does::Stays if far < 60.0 && (you.going.length() > 0.5 || clock % 9.0 < 2.5) => {
            stands.wave(clock).look(left, up)
        }
        Does::Waits => {
            stands.pack = Vec3::new(-0.50, -0.86, -0.10);
            if coming && far < 250.0 || you.going.length() < 1.0 {
                stands = stands.thumb(clock);
            }
            if far < 80.0 {
                stands.look(left, up)
            } else {
                stands
            }
        }
        _ => stands.look(left, up),
    }
}

fn hold(
    (drive, near, figure): (Res<Drive>, Res<Near>, Res<Figure>),
    others: Res<Others>,
    time: Res<Time>,
    mut people: Query<(&mut Transform, &mut Visibility, &mut Held)>,
    mut frames: Local<u32>,
) {
    // Drawn for the first moments in any case, so that the first one doesn't wait for a shader.
    *frames = frames.saturating_add(1);
    let Ok((mut at, mut seen, mut held)) = people.get_mut(figure.0.whole) else {
        return;
    };
    let Some(hiker) = &near.hiker else {
        seen.set_if_neq(if *frames < 120 {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
        return;
    };
    seen.set_if_neq(Visibility::Visible);
    let you = yours(&drive);
    let size = who(hiker).tall / person::TALL;
    let (mut spot, turned) = hiker.stance(&you);
    spot += Vec3::Y * hiker.up;
    // Short or tall, everybody sits on the same seat.
    spot += turned * Vec3::Y * person::HIP * (1.0 - size) * hiker.seated();
    *at = Transform::from_translation(spot)
        .with_rotation(turned)
        .with_scale(Vec3::splat(size));
    let eyes = match others.0.afoot {
        Some(feet) => feet + Vec3::Y * 1.6,
        None => you.at + Vec3::Y,
    };
    let mut wanted = pose(hiker, &you, eyes, near.clock);
    // The rucksack stays on the floor.
    wanted.pack.y -= hiker.up;
    let share = if *frames < 3 {
        1.0
    } else {
        1.0 - (-time.delta_secs() * 9.0).exp()
    };
    let next = held.0.towards(&wanted, share);
    if next != held.0 {
        held.0 = next;
    }
}

fn words(hiker: &Hiker, says: Says, road: &TheRoad) -> String {
    let person = who(hiker);
    let mile = &road.0.placed(road.0.index_at(hiker.to)).mile.name;
    let seat = hiker.goal.map(|goal| goal.what);
    let inside = seat == Some(Seat::Stool);
    let place = &match seat {
        Some(Seat::Stool) => "the café called HALFWAY".into(),
        Some(Seat::Log) => format!("the campsite in {mile}"),
        None => mile.clone(),
    };
    let words = match says {
        Says::Hello => {
            let hello = person.hello.replace("{}", place);
            let hello = hello.replace("! the", "! The").replace(". the", ". The");
            format!("{hello}\n({} made {} up)", person.by, person.name)
        }
        Says::Meet => format!(
            "Hello! I'm {}. I'd love a ride, if there's a seat free.",
            person.name
        ),
        Says::Join if inside => "Here, have a stool! The coffee's as good as they say.".into(),
        Says::Join => "Sit down, there's room on the other log. Isn't it quiet here?".into(),
        Says::Hey => "Hey! Wait for me!".into(),
        Says::Chat(n) => person.chat[n % person.chat.len()].into(),
        Says::Fast => person.fast.into(),
        Says::Crash => person.crash.into(),
        Says::Wet => person.wet.into(),
        Says::Soon if inside => {
            "There, the red house with the sign! Pull in, and come in for a coffee yourself.".into()
        }
        Says::Soon if seat.is_some() => {
            "The camp is down there by the water. Stop anywhere, I'll walk down.".into()
        }
        Says::Soon => format!("{place} is just up there. Anywhere behind the sign is fine."),
        Says::Past => "That was it, back there. Never mind, just stop where you like.".into(),
        Says::Bye => person.bye.into(),
    };
    format!("{}: {words}", person.name)
}

fn speak(near: Res<Near>, road: Res<TheRoad>, mut talk: ResMut<Talk>) {
    if let Some(hiker) = &near.hiker
        && let Some(says) = hiker.says
    {
        talk.say(words(hiker, says, &road));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whoever_was_added_last_is_met_first_and_everybody_has_a_turn() {
        assert_eq!(people::turn(0) as usize, PEOPLE.len() - 1);
        let mut met: Vec<_> = (0..PEOPLE.len() as i32).map(people::turn).collect();
        met.sort_unstable();
        met.dedup();
        assert_eq!(met.len(), PEOPLE.len());
        // And that one stands in the first mile.
        assert!(ride::place(ride::next(0.0, 3.0)) < road::MILE);
        assert_eq!(ride::next(0.0, 3.0), 0);
    }

    #[test]
    fn everybody_has_something_to_say() {
        for one in PEOPLE {
            assert!(one.hello.contains("{}"), "{}: where to?", one.name);
            assert!(!one.chat.is_empty() && !one.by.is_empty());
            // It has to be read while driving.
            for words in one
                .chat
                .iter()
                .chain([&one.hello, &one.fast, &one.crash, &one.wet, &one.bye])
            {
                assert!(words.len() < 120, "{} says too much: {words}", one.name);
            }
            assert!((1.4..2.0).contains(&one.tall), "{} won't fit", one.name);
        }
    }
}
