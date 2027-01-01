//! The others on the road, drawn. How they drive is in `crates/traffic`.

use crate::{
    car_body::{OtherDriver, OtherLamp, OtherWheel, Parts},
    dents::Battered,
    drive::{Drive, DriveSet},
    early::{Early, Turn},
    glow::Glow,
    greet::Greets,
    look::{CarMaterial, Weather},
    sound::Around,
    visit::Visit,
};
use ::traffic::{COUNT, Other, Traffic};
use bevy::prelude::*;

#[derive(Resource)]
pub struct Others(pub Traffic);

pub struct TrafficPlugin;

impl Plugin for TrafficPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (dress, place, hear, light).chain().after(DriveSet));
        app.add_systems(Update, get_ready.after(DriveSet));
    }
}

/// The car of one of the others: its number, and what it looks like now.
#[derive(Component)]
pub struct Seat {
    who: usize,
    life: u32,
    near: bool,
}

/// Nearer than this they have turning wheels, glass and lamps that brake.
const NEAR: f32 = 75.0;
/// Farther than this nobody sees them.
const GONE: f32 = 650.0;

fn how_far(other: &Other, drive: &Drive) -> f32 {
    other.car.pos.distance(drive.car.pos)
}

/// Gives each its body, near or far, and a new one when somebody else takes its place.
fn dress(
    mut commands: Commands,
    drive: Res<Drive>,
    others: Res<Others>,
    parts: Res<Parts>,
    mut seats: Query<(Entity, &mut Seat)>,
) {
    if seats.is_empty() {
        for who in 0..COUNT {
            commands.spawn((
                Battered::who(who),
                Seat {
                    who,
                    life: u32::MAX,
                    near: false,
                },
                Transform::default(),
                Visibility::Hidden,
            ));
        }
    }
    for (entity, mut seat) in &mut seats {
        let other = &others.0.others[seat.who];
        let far = how_far(other, &drive);
        let near = far < NEAR + if seat.near { 12.0 } else { 0.0 };
        if seat.life == other.life && seat.near == near {
            continue;
        }
        (seat.life, seat.near) = (other.life, near);
        commands
            .entity(entity)
            .despawn_related::<Children>()
            .with_children(|car| {
                if near {
                    parts.near(car, other.looks);
                } else {
                    parts.far(car, other.looks);
                }
                car.spawn((parts.shade(), Transform::from_xyz(0.0, 0.03, 0.0)));
                car.spawn((Beam, parts.beam()));
            });
    }
}

/// A camper and a car.
const KINDS: [u32; 2] = [0, 6];

/// One near and one far of each kind, soon after the start, as small as a grain of sand: before and behind the car, where
/// the picture and the mirror see them.
#[derive(Component)]
struct Grain(f32);

/// Whoever drives a car with pictures on it has none of the shaders the others need. The first to come
/// along took 59 ms of one frame.
fn get_ready(
    mut commands: Commands,
    (drive, parts, early): (Res<Drive>, Res<Parts>, Early),
    mut grains: Query<(Entity, &Grain, &mut Transform)>,
) {
    if early.begins(Turn::Others) {
        for ahead in [12.0, -12.0] {
            commands
                .spawn((
                    Grain(ahead),
                    Transform::from_scale(Vec3::ZERO),
                    Visibility::default(),
                ))
                .with_children(|car| {
                    for looks in KINDS {
                        parts.near(car, looks);
                        parts.far(car, looks);
                    }
                    car.spawn(parts.shade());
                });
        }
    }
    for (entity, grain, mut at) in &mut grains {
        *at = drive.between(&drive.car, &drive.car);
        at.translation = at.transform_point(Vec3::new(0.0, 0.5, -grain.0));
        at.scale = Vec3::splat(0.0005);
        if early.ends(Turn::Others) {
            commands.entity(entity).despawn();
        }
    }
}

pub fn place(
    drive: Res<Drive>,
    others: Res<Others>,
    (parts, visit, greets): (Res<Parts>, Res<Visit>, Res<Greets>),
    mut seats: Query<(&Seat, &mut Transform, &mut Visibility, Option<&Children>)>,
    mut wheels: Query<(&OtherWheel, &mut Transform), Without<Seat>>,
    mut lamps: Query<(&OtherLamp, &mut MeshMaterial3d<CarMaterial>)>,
    mut drivers: Query<&mut Visibility, (With<OtherDriver>, Without<Seat>)>,
) {
    for (seat, mut at, mut visible, children) in &mut seats {
        let other = &others.0.others[seat.who];
        visible.set_if_neq(if how_far(other, &drive) < GONE {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        *at = drive.between(&other.before, &other.car);
        if !seat.near {
            continue;
        }
        let braking = other.car.brake > 0.05;
        for &child in children.into_iter().flatten() {
            if let Ok((which, mut wheel_at)) = wheels.get_mut(child) {
                let wheel = other.car.wheels[which.0];
                wheel_at.translation = wheel.centre;
                wheel_at.rotation =
                    Quat::from_rotation_y(-wheel.steer) * Quat::from_rotation_x(-wheel.angle);
            } else if let Ok((lamp, mut material)) = lamps.get_mut(child) {
                let wanted = parts.lamp(lamp.0, braking);
                if material.0 != wanted {
                    material.0 = wanted;
                }
            } else if let Ok(mut driver) = drivers.get_mut(child) {
                // Out of the car, to ask how you are; or the one who moves, see greet.rs.
                let helper = others.0.helper();
                let out = visit.out() && helper.is_some_and(|helper| std::ptr::eq(helper, other));
                driver.set_if_neq(if out || greets.draws(seat.who) {
                    Visibility::Hidden
                } else {
                    Visibility::Inherited
                });
            }
        }
    }
}

/// You hear the nearest of them, and they hear you.
fn hear(
    drive: Res<Drive>,
    mut others: ResMut<Others>,
    mut around: ResMut<Around>,
    mut hooting: Local<bool>,
) {
    let hoots = around.now.horn > 0.5;
    if hoots && !*hooting {
        others.0.hoot(&drive.car);
    }
    *hooting = hoots;
    let Some(other) = others.0.nearest(drive.car.pos) else {
        around.now.ahead = 1000.0;
        around.now.other_horn = 0.0;
        return;
    };
    let to = drive.car.rot.inverse() * (other.car.pos - drive.car.pos);
    (around.now.right, around.now.ahead) = (to.x, -to.z);
    around.now.speed = other.car.speed().abs();
    around.now.rpm = other.car.rpm;
    around.now.other_horn = f32::from(u8::from(other.horn));
}

/// The light a car throws on the road.
#[derive(Component)]
struct Beam;

/// They drive with their lamps on when it gets dark, and in a storm.
fn light(
    weather: Res<Weather>,
    parts: Res<Parts>,
    mut materials: ResMut<Assets<CarMaterial>>,
    mut glows: ResMut<Assets<Glow>>,
    mut beams: Query<&mut Visibility, With<Beam>>,
    mut lit: Local<f32>,
    early: Early,
) {
    let dark = weather.night.max(0.4 * weather.cloud);
    if (dark - *lit).abs() > 0.01 {
        *lit = dark;
        parts.light(&mut materials, &mut glows, dark);
    }
    let show = if dark > 0.02 || early.getting_ready(Turn::Lamps) {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for mut beam in &mut beams {
        beam.set_if_neq(show);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_car_of_each_kind_gets_ready() {
        assert_eq!(super::KINDS.map(::traffic::camper), [true, false]);
    }
}
