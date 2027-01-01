//! What opens on your car. The doors do when you get in or out. A crash that bends the frame round a
//! door, the bonnet or the boot lid, or folds the metal beside it, springs its latch: then it swings
//! with every move of the car, and the wind gets under the bonnet. If it's worse it comes off, and so
//! does an open door that meets a tree.
//!
//! They're drawn as a part of the car until the first one opens.

use super::{
    Metal,
    bumpers::{Leaving, Loose},
};
use crate::{
    car_body::{BONNET, DOORS, Opened, PANELS, Parts, corners, hinge},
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

/// A piece of one of the panels in `car_body/panels.rs`.
#[derive(Component)]
pub struct Leaf(pub usize);

/// Seconds a door stays open for whoever gets in or out, and how fast it moves, radians a second.
const OPEN_FOR: f32 = 0.75;
const MOVES: f32 = 2.8;
/// An open door that meets something at this speed is gone, m/s.
const SNAPS: f32 = 4.0;

/// The bent frame pushes a panel out as its latch springs, radians a second: a door, and a lid, which
/// is heavier to lift. It never shuts quite again, radians. One that sprang before anybody looked is
/// open this much of the way.
const KICK: [f32; 2] = [2.6, 4.5];
const BENT: [f32; 2] = [0.05, 0.13];
const AJAR: f32 = 0.45;
/// Joules in the metal that shake every latch as loose as it gets.
const SHAKES: f32 = 40_000.0;
/// How hard the wind lifts a loose bonnet, m/s2 for a speed of 1 m/s and as its square. At this
/// speed it takes an open one away, m/s.
const LIFTS: f32 = 0.030;
const BLOWS: f32 = 31.0;

#[derive(Clone, Copy, Default, PartialEq, Debug)]
enum Held {
    #[default]
    Latched,
    /// The latch has sprung.
    Swings,
    Gone,
}

#[derive(Clone, Copy, Default)]
struct Moving {
    held: Held,
    swing: Swing,
    /// Seconds it's still held open.
    waits: f32,
}

/// Everything that opens on your car.
#[derive(Resource, Default)]
pub struct Panels {
    each: [Moving; PANELS],
    /// Which life of the car they belong to, and whether it was empty.
    life: u32,
    empty: bool,
    /// Where whoever is out was last seen.
    seen: Option<Vec3>,
}

impl Held {
    /// What a crash makes of it. Nothing mends by itself.
    fn after(self, hinge: &Hinge, wreck: &Wreck) -> Self {
        // The harder the car was hit in all, the less it takes: that shakes a latch loose.
        let shaken = (wreck.taken / SHAKES).min(1.0) * 0.75;
        let strained = hinge.strained(|p| wreck.moved_at(p));
        if self == Held::Gone || strained > hinge.tears {
            Held::Gone
        } else if self == Held::Swings || strained > hinge.springs * (1.0 - shaken) {
            Held::Swings
        } else {
            Held::Latched
        }
    }
}

/// What a loose panel feels, in the car's frame, m/s2.
fn felt(car: &Car, panel: usize) -> Vec3 {
    let wind = if panel == BONNET {
        Vec3::Y * LIFTS * car.vel.dot(car.forward()).max(0.0).powi(2)
    } else {
        Vec3::ZERO
    };
    car.rot.inverse() * (Vec3::NEG_Y * 9.81) - car.felt + wind
}

impl Moving {
    /// `bent` is as far as it still shuts once its latch has sprung, radians.
    fn pass(&mut self, hinge: &Hinge, (felt, bent): (Vec3, f32), dt: f32) {
        match self.held {
            Held::Gone => {}
            Held::Swings => {
                hinge.swing(&mut self.swing, felt, dt);
                self.swing.angle = self.swing.angle.max(bent);
            }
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

impl Panels {
    /// Another car, or the same one before a crash that's watched again.
    fn renew(&mut self, drive: &Drive) {
        *self = Self {
            life: drive.life,
            empty: drive.empty,
            ..default()
        };
        for (i, panel) in self.each.iter_mut().enumerate() {
            let hinge = hinge(i);
            panel.held = Held::Latched.after(&hinge, &drive.wreck);
            if panel.held == Held::Swings {
                panel.swing.angle = AJAR * hinge.opens;
            }
        }
    }

    fn opened(&self) -> Opened {
        let apart = |panels: &[Moving]| panels.iter().any(Moving::apart);
        let (doors, lids) = self.each.split_at(DOORS.len());
        if apart(lids) {
            Opened::Lids
        } else if apart(doors) {
            Opened::Doors
        } else {
            Opened::Nothing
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
        self.each[DOORS[usize::from(right)]].waits = OPEN_FOR;
    }
}

/// Opens them, swings them and tears them off.
pub fn swing(
    time: Res<Time>,
    (drive, others, road, tape): (Res<Drive>, Res<Others>, Res<TheRoad>, Res<Tape>),
    mut panels: ResMut<Panels>,
    mut leaving: Leaving,
    (parts, shot): (Res<Parts>, Option<Res<Shot>>),
) {
    let panels = panels.bypass_change_detection();
    if panels.life != drive.life || tape.rewound {
        panels.renew(&drive);
    }
    panels.open(&drive, others.0.afoot);
    let speed = drive.car.vel.length();
    for i in 0..PANELS {
        let (hinge, panel) = (hinge(i), &mut panels.each[i]);
        if panel.held == Held::Gone {
            continue;
        }
        let door = DOORS.contains(&i);
        let lid = usize::from(!door);
        panel.pass(&hinge, (felt(&drive.car, i), BENT[lid]), time.delta_secs());
        if let Some(open) = shot.as_ref().and_then(|shot| shot.open) {
            panel.swing.angle = open[i] * hinge.opens;
        }
        let now = panel.held.after(&hinge, &drive.wreck);
        if panel.held == Held::Latched && now == Held::Swings {
            panel.swing.speed += KICK[lid];
        }
        let at = place(&hinge, panel.swing.angle, &drive.wreck);
        let tip = drive.pose() * at * hinge.latch;
        let caught = door
            && panel.swing.angle > 0.25
            && speed > SNAPS
            && road.solid(tip, 0.12).is_some_and(|(_, deep)| deep > 0.0);
        let blown = i == BONNET && panel.swing.angle > 0.7 * hinge.opens && speed > BLOWS;
        panel.held = if caught || blown { Held::Gone } else { now };
        if panel.held == Held::Gone {
            let from = drive.pose() * at * Transform::from_translation(hinge.middle);
            let out = at.rotation * (hinge.middle - Vec3::new(0.0, 0.55, hinge.middle.z));
            let loose = Loose::panel(&drive.car, from.translation, out, corners(i));
            leaving.panel(&parts, i, &drive.wreck, (loose, from));
        }
    }
}

/// Which of the body's meshes it is, for the ones that have a shape for each `Opened`.
#[derive(Component)]
pub struct Skin(pub usize);

/// Shows them where they are.
pub fn show(
    drive: Res<Drive>,
    panels: Res<Panels>,
    parts: Res<Parts>,
    mut leaves: Query<(&Leaf, &mut Transform, &mut Visibility)>,
    mut skins: Query<(&Skin, &mut Mesh3d)>,
    mut open: Local<Opened>,
) {
    let opened = panels.opened();
    if *open != opened {
        *open = opened;
        for (skin, mut mesh) in &mut skins {
            if let Some(other) = parts.skin(skin.0, opened) {
                mesh.0 = other;
            }
        }
        for (_, _, mut visible) in &mut leaves {
            *visible = Visibility::Hidden;
        }
    }
    if opened == Opened::Nothing {
        return;
    }
    for (leaf, mut at, mut visible) in &mut leaves {
        let panel = &panels.each[leaf.0];
        visible.set_if_neq(if panel.held == Held::Gone {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
        let hinge = hinge(leaf.0);
        at.set_if_neq(place(&hinge, panel.swing.angle, &drive.wreck));
    }
}

/// All of them as parts of their own, not shown until one opens.
pub fn furnish(car: &mut ChildSpawnerCommands, parts: &Parts) {
    for panel in 0..PANELS {
        for (i, look) in parts.panel(panel).into_iter().enumerate() {
            let mut leaf = car.spawn((Leaf(panel), Metal, Visibility::Hidden));
            look.on(&mut leaf);
            // Like the car's own windows.
            if i == GLASS {
                leaf.insert(NotShadowCaster);
            }
        }
    }
}

/// Which of a panel's parts is its window.
pub const GLASS: usize = 3;

impl Leaving<'_, '_> {
    /// Leaves one on the road, as bent as it is.
    fn panel(&mut self, parts: &Parts, which: usize, wreck: &Wreck, whole: impl Bundle) {
        let middle = hinge(which).middle;
        self.lay(wreck, |commands, slot| {
            let mut panel = commands.spawn((whole, Visibility::default()));
            panel.with_children(|panel| {
                for look in parts.panel(which) {
                    let mut leaf = panel.spawn((
                        Transform::from_translation(-middle),
                        bent_tag(slot, Part::Body, true),
                    ));
                    look.on(&mut leaf);
                }
            });
            panel.id()
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use car::STEP;
    use robot::crash::Kind;

    fn after(kind: Kind, faster: f32) -> (Drive, [Held; PANELS]) {
        let road = TheRoad::default();
        let (mut drive, mut others) = Drive::before_crash(kind, 300.0, &road).expect("a place");
        drive.car.vel *= faster;
        for _ in 0..(6.0 / STEP) as usize {
            drive.decide(&others, &road);
            drive.step(&mut others, &road);
        }
        let held = std::array::from_fn(|i| {
            let hinge = hinge(i);
            println!(
                "{kind:?} x{faster} {i}: {:.3} m",
                hinge.strained(|p| drive.wreck.moved_at(p))
            );
            Held::Latched.after(&hinge, &drive.wreck)
        });
        (drive, held)
    }

    #[test]
    fn a_scrape_leaves_them_shut() {
        for kind in [Kind::Bush, Kind::Cones] {
            assert_eq!(after(kind, 1.0).1, [Held::Latched; PANELS], "{kind:?}");
        }
    }

    #[test]
    fn a_hard_crash_springs_one_and_a_harder_one_tears_it_off() {
        assert_eq!(after(Kind::Car, 1.0).1[0], Held::Swings);
        assert_eq!(after(Kind::Tree, 1.0).1[BONNET], Held::Swings);
        assert_eq!(after(Kind::Car, 2.0).1[0], Held::Gone);
    }

    #[test]
    fn a_door_opens_for_you_and_shuts_again() {
        let road = TheRoad::default();
        let (drive, _) = Drive::before_crash(Kind::Tree, 300.0, &road).expect("a tree");
        let (hinge, mut door) = (hinge(0), Moving::default());
        door.waits = OPEN_FOR;
        let mut most = 0.0f32;
        for _ in 0..180 {
            door.pass(&hinge, (felt(&drive.car, 0), BENT[0]), 1.0 / 60.0);
            most = most.max(door.swing.angle);
        }
        assert!(most > hinge.opens * 0.9 && !door.apart(), "{most}");
    }

    #[test]
    fn it_turns_about_its_hinge_even_when_thats_bent() {
        let (drive, _) = after(Kind::Tree, 1.0);
        let hinge = hinge(1);
        let bent = hinge.at + drive.wreck.moved_at(hinge.at);
        let at = place(&hinge, 0.8, &drive.wreck).transform_point(bent);
        assert!(at.distance(bent + hinge.carried(0.8)) < 1e-4);
    }

    #[test]
    fn the_wind_lifts_a_loose_bonnet() {
        let road = TheRoad::default();
        let (mut drive, _) = Drive::before_crash(Kind::Tree, 300.0, &road).expect("a tree");
        let hinge = hinge(BONNET);
        for (speed, up) in [(12.0, false), (24.0, true)] {
            drive.car.vel = drive.car.forward() * speed;
            let mut bonnet = Moving {
                held: Held::Swings,
                ..default()
            };
            for _ in 0..240 {
                bonnet.pass(&hinge, (felt(&drive.car, BONNET), BENT[1]), 1.0 / 60.0);
            }
            let angle = bonnet.swing.angle;
            assert_eq!(angle > 0.7 * hinge.opens, up, "{speed} m/s: {angle}");
        }
    }
}
