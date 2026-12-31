//! Your car's doors: they open when you get in or out, spring open when a crash bends the frame
//! round them, swing with every move of the car then, and come off if it's worse, or if an open one
//! meets a tree.
//!
//! They're drawn as a part of the car until the first one opens.

use super::{
    Metal,
    bumpers::{Leaving, Loose},
};
use crate::{
    car_body::{Parts, hinge},
    drive::Drive,
    look::{Part, bent_tag},
    replay::Tape,
    shot::Shot,
    traffic::Others,
    world::TheRoad,
};
use bevy::{light::NotShadowCaster, prelude::*};
use car::{Car, Ground};
use coach::{Hinge, Swing};
use wreck::Wreck;

/// A part of a door: 0 the left one, 1 the right.
#[derive(Component)]
pub struct Leaf(pub usize);

/// Seconds a door stays open for whoever gets in or out, and how fast it moves, radians a second.
const OPEN_FOR: f32 = 0.75;
const MOVES: f32 = 2.8;
/// An open door that meets something at this speed is gone, m/s.
const SNAPS: f32 = 4.0;

/// The bent frame pushes a door out as its latch springs, radians a second. One that sprang before
/// anybody looked is open this far.
const KICK: f32 = 1.8;
const AJAR: f32 = 0.6;

#[derive(Clone, Copy, Default, PartialEq, Debug)]
enum Held {
    #[default]
    Latched,
    /// The latch has sprung.
    Swings,
    Gone,
}

#[derive(Clone, Copy, Default)]
struct Door {
    held: Held,
    swing: Swing,
    /// Seconds it's still held open.
    waits: f32,
}

/// The doors of your car.
#[derive(Resource, Default)]
pub struct Doors {
    each: [Door; 2],
    /// Which life of the car they belong to, and whether it was empty.
    life: u32,
    empty: bool,
    /// Where whoever is out was last seen.
    seen: Option<Vec3>,
}

impl Held {
    /// What a crash makes of it. Nothing mends by itself.
    fn after(self, hinge: &Hinge, wreck: &Wreck) -> Self {
        let strained = hinge.strained(|p| wreck.moved_at(p));
        if self == Held::Gone || strained > hinge.tears {
            Held::Gone
        } else if self == Held::Swings || strained > hinge.springs {
            Held::Swings
        } else {
            Held::Latched
        }
    }
}

/// What a loose thing in the car feels, in the car's frame, m/s2.
fn felt(car: &Car) -> Vec3 {
    car.rot.inverse() * (Vec3::NEG_Y * 9.81) - car.felt
}

impl Door {
    fn pass(&mut self, hinge: &Hinge, car: &Car, dt: f32) {
        match self.held {
            Held::Gone => {}
            Held::Swings => hinge.swing(&mut self.swing, felt(car), dt),
            Held::Latched => {
                self.waits = (self.waits - dt).max(0.0);
                let to = if self.waits > 0.0 { hinge.opens } else { 0.0 };
                let step = MOVES * dt;
                self.swing.angle += (to - self.swing.angle).clamp(-step, step);
                self.swing.speed = 0.0;
            }
        }
    }

    /// Whether it's more than a part of the body.
    fn apart(&self) -> bool {
        self.held != Held::Latched || self.swing.angle > 0.0
    }
}

/// Where a door is drawn, in its car. The graphics card has bent it already (`look/bend.rs`), so it
/// turns about where its hinge is now.
fn place(hinge: &Hinge, angle: f32, wreck: &Wreck) -> Transform {
    let at = hinge.at + wreck.moved_at(hinge.at);
    let turn = hinge.rotation(angle);
    Transform::from_translation(at + hinge.carried(angle) - turn * at).with_rotation(turn)
}

impl Doors {
    /// Another car, or the same one before a crash that's watched again.
    fn renew(&mut self, drive: &Drive) {
        *self = Self {
            life: drive.life,
            empty: drive.empty,
            ..default()
        };
        for (door, side) in self.each.iter_mut().zip([-1.0, 1.0]) {
            door.held = Held::Latched.after(&hinge(side), &drive.wreck);
            if door.held == Held::Swings {
                door.swing.angle = AJAR;
            }
        }
    }

    /// Opens one for whoever has just got in or out.
    fn open(&mut self, drive: &Drive, afoot: Option<Vec3>) {
        self.seen = afoot.or(self.seen);
        if self.empty == drive.empty {
            return;
        }
        self.empty = drive.empty;
        let Some(at) = self.seen else {
            return;
        };
        let right = drive
            .pose()
            .compute_affine()
            .inverse()
            .transform_point3(at)
            .x
            > 0.0;
        self.each[usize::from(right)].waits = OPEN_FOR;
    }
}

/// Opens, swings and tears the doors off.
pub fn swing(
    time: Res<Time>,
    (drive, others, road, tape): (Res<Drive>, Res<Others>, Res<TheRoad>, Res<Tape>),
    mut doors: ResMut<Doors>,
    mut leaving: Leaving,
    (parts, shot): (Res<Parts>, Option<Res<Shot>>),
) {
    let doors = doors.bypass_change_detection();
    if doors.life != drive.life || tape.rewound {
        doors.renew(&drive);
    }
    doors.open(&drive, others.0.afoot);
    for (i, side) in [-1.0, 1.0].into_iter().enumerate() {
        let (hinge, door) = (hinge(side), &mut doors.each[i]);
        if door.held == Held::Gone {
            continue;
        }
        door.pass(&hinge, &drive.car, time.delta_secs());
        if let Some(open) = shot.as_ref().and_then(|shot| shot.doors) {
            door.swing.angle = open[i] * hinge.opens;
        }
        let now = door.held.after(&hinge, &drive.wreck);
        if door.held == Held::Latched && now == Held::Swings {
            door.swing.speed += KICK;
        }
        let at = place(&hinge, door.swing.angle, &drive.wreck);
        let tip = drive.pose() * at * hinge.latch;
        let caught = door.swing.angle > 0.25
            && drive.car.vel.length() > SNAPS
            && road.solid(tip, 0.12).is_some_and(|(_, deep)| deep > 0.0);
        door.held = if caught { Held::Gone } else { now };
        if door.held == Held::Gone {
            let from = drive.pose() * at * Transform::from_translation(hinge.middle);
            let loose = Loose::door(&drive.car, from.translation, side);
            leaving.door(&parts, i, &drive.wreck, (loose, from));
        }
    }
}

/// Which of the body's meshes it is, for the ones that have two shapes: with the doors in them, and
/// with holes instead.
#[derive(Component)]
pub struct Skin(pub usize);

/// Shows them where they are.
pub fn show(
    drive: Res<Drive>,
    doors: Res<Doors>,
    parts: Res<Parts>,
    mut leaves: Query<(&Leaf, &mut Transform, &mut Visibility)>,
    mut skins: Query<(&Skin, &mut Mesh3d)>,
    mut open: Local<bool>,
) {
    let apart = doors.each.iter().any(Door::apart);
    if *open != apart {
        *open = apart;
        for (skin, mut mesh) in &mut skins {
            if let Some(other) = parts.skin(skin.0, apart) {
                mesh.0 = other;
            }
        }
        for (_, _, mut visible) in &mut leaves {
            *visible = Visibility::Hidden;
        }
    }
    if !apart {
        return;
    }
    for (leaf, mut at, mut visible) in &mut leaves {
        let door = &doors.each[leaf.0];
        visible.set_if_neq(if door.held == Held::Gone {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
        let hinge = hinge([-1.0, 1.0][leaf.0]);
        at.set_if_neq(place(&hinge, door.swing.angle, &drive.wreck));
    }
}

/// The doors as parts of their own, not shown until one opens.
pub fn furnish(car: &mut ChildSpawnerCommands, parts: &Parts) {
    for side in 0..2 {
        for (i, look) in parts.door(side).into_iter().enumerate() {
            let mut leaf = car.spawn((Leaf(side), Metal, Visibility::Hidden));
            look.on(&mut leaf);
            // Like the car's own windows.
            if i == GLASS {
                leaf.insert(NotShadowCaster);
            }
        }
    }
}

/// Which of a door's parts is its window.
pub const GLASS: usize = 3;

impl Leaving<'_, '_> {
    /// Leaves door `side` on the road, as bent as it is.
    fn door(&mut self, parts: &Parts, side: usize, wreck: &Wreck, whole: impl Bundle) {
        let middle = hinge([-1.0, 1.0][side]).middle;
        self.lay(wreck, |commands, slot| {
            let mut door = commands.spawn((whole, Visibility::default()));
            door.with_children(|door| {
                for look in parts.door(side) {
                    let mut leaf = door.spawn((
                        Transform::from_translation(-middle),
                        bent_tag(slot, Part::Body, true),
                    ));
                    look.on(&mut leaf);
                }
            });
            door.id()
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use car::STEP;
    use robot::crash::Kind;

    fn after(kind: Kind, faster: f32) -> (Drive, [Held; 2]) {
        let road = TheRoad::default();
        let (mut drive, mut others) = Drive::before_crash(kind, 300.0, &road).expect("a place");
        drive.car.vel *= faster;
        for _ in 0..(6.0 / STEP) as usize {
            drive.decide(&others, &road);
            drive.step(&mut others, &road);
        }
        let held = [-1.0, 1.0].map(|side| {
            let hinge = hinge(side);
            println!(
                "{kind:?} x{faster} {side}: {:.3} m",
                hinge.strained(|p| drive.wreck.moved_at(p))
            );
            Held::Latched.after(&hinge, &drive.wreck)
        });
        (drive, held)
    }

    #[test]
    fn a_scrape_leaves_them_shut() {
        for kind in [Kind::Bush, Kind::Cones] {
            assert_eq!(after(kind, 1.0).1, [Held::Latched; 2], "{kind:?}");
        }
    }

    #[test]
    fn a_hard_crash_springs_one_and_a_harder_one_tears_it_off() {
        assert_eq!(after(Kind::Car, 1.0).1, [Held::Swings, Held::Latched]);
        assert_eq!(after(Kind::Car, 2.0).1[0], Held::Gone);
    }

    #[test]
    fn a_door_opens_for_you_and_shuts_again() {
        let road = TheRoad::default();
        let (drive, _) = Drive::before_crash(Kind::Tree, 300.0, &road).expect("a tree");
        let (hinge, mut door) = (hinge(-1.0), Door::default());
        door.waits = OPEN_FOR;
        let mut most = 0.0f32;
        for _ in 0..180 {
            door.pass(&hinge, &drive.car, 1.0 / 60.0);
            most = most.max(door.swing.angle);
        }
        assert!(most > hinge.opens * 0.9 && !door.apart(), "{most}");
    }

    #[test]
    fn it_turns_about_its_hinge_even_when_thats_bent() {
        let (drive, _) = after(Kind::Tree, 1.0);
        let hinge = hinge(1.0);
        let bent = hinge.at + drive.wreck.moved_at(hinge.at);
        let at = place(&hinge, 0.8, &drive.wreck).transform_point(bent);
        assert!(at.distance(bent + hinge.carried(0.8)) < 1e-4);
    }
}
