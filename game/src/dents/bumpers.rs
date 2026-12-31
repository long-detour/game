//! Bumpers that hang, fall off and tumble down the road.

use super::Battered;
use crate::{
    drive::Drive,
    look::{Bends, CarMaterial, Part, bent_tag},
    replay::Tape,
    sparks::Sparks,
    traffic::Others,
    world::TheRoad,
};
use bevy::{ecs::system::SystemParam, prelude::*, render::renderer::RenderQueue};
use car::{Car, Ground};
use wreck::Wreck;

/// 0 the front one, 1 the rear one. Its mesh is around its own middle.
#[derive(Component)]
pub struct Bumper(pub usize, pub Vec3);

/// A bumper hangs from one end when its end of the car is folded this far, and falls off at that,
/// in metres.
const HANGS: f32 = 0.10;
pub const FALLS: f32 = 0.30;
/// Bumpers on the road, the newest over the oldest.
#[derive(Resource, Default)]
pub struct Fallen {
    all: [Option<Entity>; MOST_FALLEN],
    next: usize,
}

pub const MOST_FALLEN: usize = 10;

/// What it takes to leave a bumper on the road.
#[derive(SystemParam)]
pub struct Leaving<'w, 's> {
    commands: Commands<'w, 's>,
    fallen: ResMut<'w, Fallen>,
    bends: Res<'w, Bends>,
    queue: Res<'w, RenderQueue>,
}

impl Leaving<'_, '_> {
    /// It stays as bent as it came off, whatever becomes of its car.
    fn leave(&mut self, end: usize, wreck: &Wreck, bumper: impl Bundle) {
        let place = self.fallen.next;
        self.fallen.next = (place + 1) % MOST_FALLEN;
        let slot = Bends::fallen(place);
        self.bends.send(&self.queue, slot, wreck.moved());
        let part = if end == 0 {
            Part::FrontBumper
        } else {
            Part::RearBumper
        };
        let new = self.commands.spawn((bumper, bent_tag(slot, part))).id();
        if let Some(old) = self.fallen.all[place].replace(new) {
            self.commands.entity(old).despawn();
        }
    }
}

#[derive(Component)]
pub struct Loose {
    /// How far back its ends reach from its middle: the front one's is positive.
    back: f32,
    vel: Vec3,
    ang: Vec3,
    still: f32,
}

impl Loose {
    /// The one at this `end`, letting go of `car` drawn at `pose`, last hit on this `side`.
    fn off(car: &Car, pose: &Transform, from: Transform, (end, side): (usize, f32)) -> Self {
        let out = pose.rotation * if end == 0 { Vec3::NEG_Z } else { Vec3::Z };
        let arm = from.translation - car.pos;
        Self {
            back: if end == 0 { 0.35 } else { -0.35 },
            vel: (car.vel + car.ang.cross(arm)) * 0.8 + out * 1.5 + Vec3::Y * 2.2,
            ang: car.ang + pose.rotation * Vec3::new(3.0, 1.5 * side, 2.5),
            still: 0.0,
        }
    }
}

/// Yours and the others.
#[derive(SystemParam)]
pub struct AllCars<'w> {
    drive: Res<'w, Drive>,
    others: Res<'w, Others>,
}

impl AllCars<'_> {
    pub fn yours(&self) -> &Drive {
        &self.drive
    }

    /// See [`Battered::who`].
    pub fn car(&self, who: Option<usize>) -> (&Car, &Wreck) {
        let others = &self.others.0;
        who.map_or((&self.drive.car, &self.drive.wreck), |who| {
            (&others.others[who].car, &others.wrecks[who])
        })
    }
}

type BumperParts<'a> = (
    &'a Bumper,
    &'a mut Transform,
    &'a mut Visibility,
    &'a Mesh3d,
    &'a MeshMaterial3d<CarMaterial>,
);

/// When a crash is watched again, what fell off in it is back on the car.
pub fn rewind(mut commands: Commands, tape: Res<Tape>, mut fallen: ResMut<Fallen>) {
    if tape.rewound {
        for bumper in fallen.all.iter_mut().filter_map(Option::take) {
            commands.entity(bumper).despawn();
        }
    }
}

/// Lets the bumpers of battered cars hang and fall.
pub fn hang(
    mut leaving: Leaving,
    time: Res<Time>,
    all: AllCars,
    mut cars: Query<(&mut Battered, &Transform, &Children)>,
    mut bumpers: Query<BumperParts, Without<Battered>>,
    mut sparks: ResMut<Sparks>,
) {
    for (mut hurt, pose, children) in &mut cars {
        let (car, wreck) = all.car(hurt.who);
        for &child in children {
            let Ok((bumper, mut at, mut visible, mesh, material)) = bumpers.get_mut(child) else {
                continue;
            };
            let end = bumper.0;
            let taken = hurt.ends[end];
            // Where its part of the car is now; the graphics card bends it round that (`look/bend.rs`).
            let place = bumper.1 + wreck.moved_at(bumper.1);
            visible.set_if_neq(if taken < FALLS {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
            if taken < HANGS {
                at.set_if_neq(Transform::from_translation(place));
            } else if taken < FALLS {
                // One end holds, the other swings just above the road.
                let shake = (time.elapsed_secs() * 31.0).sin() * (car.speed() / 40.0).min(1.0);
                let turn = Quat::from_rotation_z(hurt.side * (-0.17 + 0.03 * shake));
                let holds = Vec3::X * -hurt.side * 0.8;
                *at = Transform::from_translation(place + holds - turn * holds).with_rotation(turn);
                // Its low end drags every now and then.
                if car.speed() > 5.0 && shake > 0.1 {
                    let end = *pose * at.transform_point(Vec3::X * hurt.side * 0.8);
                    let floor = car.wheels[0].contact.y;
                    let count = car.speed() * 4.0 * time.delta_secs();
                    sparks.throw(end.with_y(floor + 0.03), car.vel, floor, count);
                }
            } else if !hurt.dropped[end] {
                hurt.dropped[end] = true;
                let from = *pose * at.with_translation(place);
                let loose = Loose::off(car, pose, from, (end, hurt.side));
                leaving.leave(end, wreck, (loose, from, mesh.clone(), material.clone()));
            }
        }
    }
}

/// Where a loose bumper touches the road, around its middle: it wraps round the car's corners.
fn corners(back: f32) -> [Vec3; 5] {
    [
        Vec3::new(-0.87, 0.0, back),
        Vec3::new(0.87, 0.0, back),
        Vec3::new(-0.6, 0.0, 0.0),
        Vec3::new(0.6, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 0.0),
    ]
}

/// One step of a bumper on its own, for a mass of 1.
fn fall(loose: &mut Loose, at: &mut Transform, ground: &impl Ground, dt: f32) {
    const INERTIA: f32 = 0.22;
    loose.vel.y -= 9.81 * dt;
    let mut touches = false;
    for local in corners(loose.back) {
        let arm = at.rotation * local;
        let point = at.translation + arm;
        let under = ground.at(point.x, point.z);
        let depth = under.height + 0.045 - point.y;
        if depth <= 0.0 {
            continue;
        }
        touches = true;
        let out = under.normal;
        at.translation += out * depth * 0.4;
        let v = loose.vel + loose.ang.cross(arm);
        let into = -v.dot(out);
        if into <= 0.0 {
            continue;
        }
        let yields = |axis: Vec3| 1.0 + arm.cross(axis).length_squared() / INERTIA;
        let bounce = if into > 1.0 { 1.3 } else { 1.0 };
        let hit = into * bounce / yields(out);
        let along = v + out * into;
        let slide = along.length();
        let mut push = out * hit;
        if slide > 0.01 {
            let axis = -along / slide;
            push += axis * (hit * 0.45).min(slide / yields(axis));
        }
        loose.vel += push;
        loose.ang += arm.cross(push) / INERTIA;
    }
    if touches {
        loose.ang *= 1.0 - 1.5 * dt;
    }
    loose.ang = loose.ang.clamp_length_max(25.0);
    at.translation += loose.vel * dt;
    at.rotation = (Quat::from_scaled_axis(loose.ang * dt) * at.rotation).normalize();
    if touches && loose.vel.length_squared() < 0.09 && loose.ang.length_squared() < 0.25 {
        loose.still += dt;
    } else {
        loose.still = 0.0;
    }
}

pub fn tumble(
    mut commands: Commands,
    time: Res<Time>,
    drive: Res<Drive>,
    road: Res<TheRoad>,
    mut fallen: ResMut<Fallen>,
    mut loose: Query<(Entity, &mut Loose, &mut Transform)>,
    mut sparks: ResMut<Sparks>,
) {
    for (entity, mut loose, mut at) in &mut loose {
        let from = at.translation - drive.car.pos;
        if from.length_squared() > 350.0 * 350.0 {
            for place in &mut fallen.all {
                place.take_if(|e| *e == entity);
            }
            commands.entity(entity).despawn();
            continue;
        }
        // Drive into one and it flies.
        let local = drive.car.rot.inverse() * from;
        let v = drive.car.vel - loose.vel;
        if local.x.abs() < 1.3 && local.z.abs() < 2.3 && v.dot(from) > 6.0 {
            loose.still = 0.0;
            loose.vel += v * 0.9 + Vec3::Y * 2.0;
            loose.ang += v.cross(Vec3::Y) * -0.4;
        }
        if loose.still > 0.5 {
            continue;
        }
        let steps = (time.delta_secs().min(0.1) * 120.0).ceil().max(1.0);
        let dt = time.delta_secs().min(0.1) / steps;
        for _ in 0..steps as usize {
            fall(&mut loose, &mut at, &*road, dt);
        }
        let floor = road.at(at.translation.x, at.translation.z).height;
        if at.translation.y < floor + 0.25 && loose.vel.length() > 4.0 {
            let count = loose.vel.length() * 4.0 * time.delta_secs();
            sparks.throw(at.translation.with_y(floor + 0.03), loose.vel, floor, count);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Flat;
    impl Ground for Flat {
        fn at(&self, _: f32, _: f32) -> car::Hit {
            car::Hit::asphalt(0.0, Vec3::Y)
        }
    }

    #[test]
    fn a_bumper_tumbles_and_comes_to_rest() {
        let mut loose = Loose {
            back: 0.35,
            vel: Vec3::new(2.0, 2.2, -20.0),
            ang: Vec3::new(3.0, 1.5, 2.5),
            still: 0.0,
        };
        let mut at = Transform::from_xyz(0.0, 0.43, 0.0);
        let (mut time, mut highest) = (0.0, 0.0f32);
        while loose.still < 0.5 {
            fall(&mut loose, &mut at, &Flat, 1.0 / 120.0);
            time += 1.0 / 120.0;
            highest = highest.max(at.translation.y);
            assert!(time < 15.0, "still moving: {} {}", loose.vel, loose.ang);
        }
        println!(
            "at rest after {time:.1} s, {:.0} m on, highest {highest:.1} m",
            -at.translation.z
        );
        assert!(highest < 2.5 && at.translation.y > -0.1);
        assert!((10.0..80.0).contains(&-at.translation.z));
    }
}
