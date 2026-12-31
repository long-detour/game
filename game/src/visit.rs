//! Whoever stops for you after a crash gets out, comes over and asks. That they stop is in
//! `crates/traffic/src/kind.rs`; this is the walk to you and back.

use crate::{
    drive::{Drive, DriveSet},
    person::{
        self, Clothes, Hat, Held, Person, Pose, Skin,
        feet::{Feet, yaw_of},
        seen::{Seen, looks},
        talk::{self, Talk},
    },
    replay::Tape,
    shot::Shot,
    sound::Around,
    traffic::Others,
    world::TheRoad,
};
use bevy::prelude::*;
use road::Road;

pub struct VisitPlugin;

impl Plugin for VisitPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Visit>()
            .add_systems(Startup, spawn)
            .add_systems(
                Update,
                (visit, hold).chain().after(DriveSet).before(talk::speak),
            );
    }
}

/// The driver's door, in a car.
const DOOR: Vec3 = Vec3::new(-1.25, 0.0, 0.25);
/// How near they come to somebody on foot, metres.
const NEAR: f32 = 1.5;

const DRIVERS: [Clothes; 3] = [
    Clothes {
        skin: 0xc48f70,
        hair: 0x5a4028,
        long: 0.02,
        hat: Hat::None,
        jacket: 0x3d5a45,
        trousers: 0x3a3f4a,
        shoes: 0x2b2420,
        pack: 0x3a3f4a,
    },
    Clothes {
        skin: 0x6b4630,
        hair: 0x17110e,
        long: 0.10,
        hat: Hat::None,
        jacket: 0xa8552f,
        trousers: 0x2c3444,
        shoes: 0x4a3a2c,
        pack: 0x3a3f4a,
    },
    Clothes {
        skin: 0xe2b79c,
        hair: 0xb58a4c,
        long: 0.05,
        hat: Hat::Beanie(0x2f4a6b),
        jacket: 0x8a8f96,
        trousers: 0x4a4038,
        shoes: 0x26282c,
        pack: 0x3a3f4a,
    },
];

const ASKS: [&str; 3] = [
    "Are you all right? That sounded terrible from back there.",
    "Hey, are you hurt? Take your time, I'll wait a moment.",
    "Oh dear. Is everybody in one piece?",
];
const LEAVES: [&str; 3] = [
    "Good. Then I'll be on my way. Take it slowly!",
    "You look fine to me. The car, less so. Take care!",
    "Well, if you're sure. Safe travels!",
];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Does {
    /// Sits in their car, or there's nobody.
    #[default]
    Drives,
    Comes,
    Asks,
    Returns,
}

#[derive(Resource, Default)]
struct Visit {
    does: Does,
    feet: Feet,
    /// How many there have been, so that it isn't always the same one.
    count: usize,
}

/// What they see: their own car, yours, and you if you're on foot.
struct Scene {
    theirs: Seen,
    yours: Seen,
    walker: Option<Vec3>,
    /// They've time to come over.
    visits: bool,
}

/// What's new.
#[derive(Clone, Copy, Debug, PartialEq)]
enum News {
    GotOut,
    Asks,
    Leaves,
    GotIn,
}

impl Visit {
    fn live(&mut self, road: &Road, scene: &Scene, dt: f32) -> Option<News> {
        let cars = [scene.theirs, scene.yours];
        let door = scene.theirs.at + scene.theirs.turned * DOOR;
        let before = self.does;
        match self.does {
            Does::Drives => {
                if scene.visits {
                    self.does = Does::Comes;
                    self.count += 1;
                    self.feet = Feet {
                        at: door.with_y(road.height(door.x, door.z)),
                        yaw: yaw_of(scene.theirs.turned * Vec3::NEG_X),
                        ..default()
                    };
                    return Some(News::GotOut);
                }
            }
            Does::Comes | Does::Asks if !scene.visits => self.does = Does::Returns,
            Does::Comes => {
                let to = self.beside(scene);
                if self.feet.walk(road, &cars, to, dt) {
                    self.does = Does::Asks;
                }
            }
            Does::Asks => {
                let you = scene.walker.unwrap_or(scene.yours.at);
                self.feet.turn(yaw_of(you - self.feet.at), 4.0 * dt);
                if let Some(you) = scene.walker {
                    self.feet.room(road, you, dt);
                }
            }
            Does::Returns => {
                if self.feet.walk(road, &cars, door, dt) {
                    self.does = Does::Drives;
                    return Some(News::GotIn);
                }
            }
        }
        match (before, self.does) {
            (Does::Comes, Does::Asks) => Some(News::Asks),
            (Does::Asks, Does::Returns) => Some(News::Leaves),
            _ => None,
        }
    }

    /// Where they stand to talk to you: at whichever of your windows is nearer, or before you.
    fn beside(&self, scene: &Scene) -> Vec3 {
        if let Some(you) = scene.walker {
            let from = (self.feet.at - you).with_y(0.0);
            return you + from.normalize_or(Vec3::X) * NEAR.min(from.length());
        }
        let side = if scene.yours.within(self.feet.at).x < 0.0 {
            -1.65
        } else {
            1.65
        };
        scene.yours.at + scene.yours.turned * Vec3::new(side, 0.0, 0.1)
    }
}

#[derive(Resource)]
struct Figure(Person);

fn spawn(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, skin: Res<Skin>) {
    let body = meshes.add(person::mesh(&DRIVERS[0]));
    let person = skin.person(&mut commands, body);
    commands.entity(person.whole).insert(Visibility::Hidden);
    commands.insert_resource(Figure(person));
}

fn visit(
    mut commands: Commands,
    (drive, others, road): (Res<Drive>, Res<Others>, Res<TheRoad>),
    (time, tape): (Res<Time>, Res<Tape>),
    (mut visit, mut talk, mut around): (ResMut<Visit>, ResMut<Talk>, ResMut<Around>),
    (figure, mut meshes): (Res<Figure>, ResMut<Assets<Mesh>>),
    shot: Option<Res<Shot>>,
) {
    let Some(helper) = others.0.helper() else {
        visit.does = Does::Drives;
        return;
    };
    if tape.plays() {
        return;
    }
    let dt = time.delta_secs().min(0.05);
    let (mine, theirs) = (drive.pose(), drive.between(&helper.before, &helper.car));
    let seen = |pose: Transform, going| Seen {
        at: pose.translation,
        turned: pose.rotation,
        going,
    };
    let scene = Scene {
        theirs: seen(theirs, helper.car.vel),
        yours: seen(mine, drive.car.vel),
        walker: others.0.afoot,
        visits: helper.visits(),
    };
    let mut news = visit.live(&road.0, &scene, dt);
    // For a picture they've been on their way for a while.
    let ahead = shot
        .filter(|_| news.is_some())
        .map_or(0.0, |shot| shot.visit);
    for _ in 0..(ahead / 0.02) as u32 {
        news = visit.live(&road.0, &scene, 0.02).or(news);
    }
    if visit.does != Does::Drives {
        visit.feet.mind(&road.0, &scene.yours, dt);
        for other in &others.0.others {
            let pose = drive.between(&other.before, &other.car);
            visit.feet.mind(&road.0, &seen(pose, other.car.vel), dt);
        }
    }
    let which = visit.count % DRIVERS.len();
    match news {
        Some(News::GotOut) => {
            let body = meshes.add(person::mesh(&DRIVERS[which]));
            commands.entity(figure.0.skin).insert(Mesh3d(body));
            around.now.door = 0.5;
        }
        Some(News::Asks) => talk.say(ASKS[which].into()),
        Some(News::Leaves) => talk.say(LEAVES[which].into()),
        Some(News::GotIn) => around.now.door = 0.5,
        None => {}
    }
}

fn hold(
    (visit, figure, drive): (Res<Visit>, Res<Figure>, Res<Drive>),
    (others, time): (Res<Others>, Res<Time>),
    mut people: Query<(&mut Transform, &mut Visibility, &mut Held)>,
) {
    let Ok((mut at, mut seen, mut held)) = people.get_mut(figure.0.whole) else {
        return;
    };
    if visit.does == Does::Drives {
        seen.set_if_neq(Visibility::Hidden);
        return;
    }
    seen.set_if_neq(Visibility::Visible);
    let feet = &visit.feet;
    let (spot, turned) = feet.stance();
    *at = Transform::from_translation(spot).with_rotation(turned);
    let your_eyes = match others.0.afoot {
        Some(you) => you + Vec3::Y * 1.6,
        None => drive.car.pos + Vec3::Y,
    };
    let mut wanted = if feet.fast > 0.0 {
        Pose::walk(feet.step, feet.fast)
    } else {
        let (left, up) = looks(turned, spot + Vec3::Y * 1.6, your_eyes);
        Pose::default().look(left, up)
    };
    // Only out of the car for a moment, so the rucksack stays there.
    wanted.pack = Vec3::Y * -90.0;
    let share = 1.0 - (-time.delta_secs() * 9.0).exp();
    held.0 = held.0.towards(&wanted, share);
    held.0.pack = wanted.pack;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::PI;

    const DT: f32 = 1.0 / 60.0;

    #[test]
    fn they_come_and_ask_and_are_back_in_time() {
        let road = Road::default();
        let f = road.at(300.0);
        let stands = |lateral: f32, along: f32, turn: f32| Seen {
            at: road.beside(300.0 + along, lateral),
            turned: Quat::from_rotation_y(yaw_of(f.fwd) + turn),
            going: Vec3::ZERO,
        };
        // Behind you on your side, coming the other way, and with you across the road.
        for (theirs, yours) in [
            (stands(3.4, -11.0, 0.0), stands(1.8, 0.0, 0.0)),
            (stands(-3.4, 11.0, PI), stands(1.8, 0.0, 0.0)),
            (stands(3.4, -11.0, 0.0), stands(0.0, 0.0, 1.4)),
        ] {
            let mut visit = Visit::default();
            let mut news = vec![];
            // As long as `kind.rs` gives them: 12 s, and then 7 s for the way back.
            for i in 0..(19.0 / DT) as u32 {
                let scene = Scene {
                    theirs,
                    yours,
                    walker: None,
                    visits: (i as f32) * DT < 12.0,
                };
                if let Some(new) = visit.live(&road, &scene, DT) {
                    news.push(new);
                    println!("{new:?} after {:.1} s", i as f32 * DT);
                }
                let before = visit.feet.at;
                visit.feet.mind(&road, &yours, DT);
                assert!(visit.feet.at.distance(before) < 0.01, "through your car");
            }
            assert_eq!(news, [News::GotOut, News::Asks, News::Leaves, News::GotIn]);
        }
    }
}
