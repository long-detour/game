//! What you see from the driver's seat: the dashboard with its dials, the wheel, and the inside of
//! the roof. Only your own car has them, and only while you sit in it.

use super::{
    Body,
    cabin::{DIAL_Y, DIAL_Z, DIALS, STEEL, points, scales},
    coupe::BLACK,
    paint::WARM,
    parts::{Material, Parts},
    shape::{Shape, hex, steel},
};
use crate::{
    camera::{Fixed, MainCamera, View},
    drive::Drive,
};
use bevy::{light::NotShadowCaster, prelude::*};
use std::f32::consts::TAU;

/// The eyes of whoever drives, in the car.
pub const EYE: Vec3 = Vec3::new(-0.33, 1.085, 0.17);

/// The middle of the steering wheel. It leans towards the driver.
const WHEEL: Vec3 = Vec3::new(-0.33, 0.905, -0.10);
const LEAN: f32 = -0.42;
const RIM: f32 = 0.155;
/// How much further the steering wheel turns than the front wheels do.
const GEARING: f32 = 5.0;

/// Seen from this seat only.
#[derive(Component)]
pub struct Within;
#[derive(Component)]
pub struct SteeringWheel;
#[derive(Component)]
pub struct Needle(usize);

pub fn wheel() -> Shape {
    let mut s = Shape {
        colour: hex(BLACK),
        ..default()
    };
    let at = |turn: f32, r: f32| Vec3::new(r * turn.sin(), r * turn.cos(), 0.0);
    // Made lying down and then stood up: a tube that climbs has a seam where it's steepest.
    // It overlaps itself by a piece at each end.
    let ring = |s: &mut Shape, r: f32, thick: f32, sides: usize| {
        let first = s.positions.len();
        let round: Vec<Vec3> = (-1..=41)
            .map(|i| at(TAU * i as f32 / 40.0, r))
            .map(|p| Vec3::new(p.x, 0.0, -p.y))
            .collect();
        s.tube(&round, thick, sides);
        let (places, normals) = (&mut s.positions[first..], &mut s.normals[first..]);
        for corner in places.iter_mut().chain(normals) {
            *corner = [corner[0], -corner[2], corner[1]];
        }
    };
    ring(&mut s, RIM, 0.0125, 10);
    s.ellipsoid(Vec3::ZERO, Vec3::new(0.036, 0.036, 0.017));
    s.colour = steel(STEEL);
    ring(&mut s, 0.037, 0.003, 6);
    // One sees by them how far it's turned. Two point a little up: the lower half is out of sight.
    for turn in [0.19, 0.5, 0.81] {
        // Each is a pair of wires, closer together at the hub.
        for side in [-1.0, 1.0] {
            let aside = at(TAU * (turn + 0.25), side);
            let ends = [
                at(TAU * turn, 0.034) + aside * 0.006,
                at(TAU * turn, RIM) + aside * 0.010,
            ];
            s.tube(&ends, 0.0036, 6);
        }
    }
    s
}

/// The same where it is in the car while that goes straight on, for those nobody looks out of.
pub fn wheel_in_place() -> Shape {
    let (mut s, at) = (wheel(), turned(0.0));
    for p in &mut s.positions {
        *p = (at * Vec3::from(*p)).to_array();
    }
    for n in &mut s.normals {
        *n = (at.rotation * Vec3::from(*n)).to_array();
    }
    s
}

fn needle() -> Shape {
    let mut s = Shape::default();
    s.tube(&[Vec3::Y * -0.007, Vec3::Y * 0.033], 0.0010, 4);
    s
}

/// What the strokes and the needles are made of.
pub fn glowing() -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgb(0.85, 0.82, 0.74),
        perceptual_roughness: 0.7,
        emissive: WARM * 0.35,
        ..default()
    }
}

pub fn furnish(
    car: &mut ChildSpawnerCommands,
    parts: &Parts,
    glow: Material,
    meshes: &mut Assets<Mesh>,
) {
    let matte = &parts.paints.matte;
    let mut part = |shape: Shape, material: &Material, at: Transform| {
        car.spawn((
            Mesh3d(meshes.add(shape.mesh())),
            MeshMaterial3d(material.clone()),
            at,
        ))
        .id()
    };
    let wheel = part(wheel(), matte, turned(0.0));
    let mut within = vec![part(scales(), &glow, Transform::IDENTITY)];
    let needles = DIALS.map(|(x, _)| {
        part(
            needle(),
            &glow,
            Transform::from_xyz(x, DIAL_Y, DIAL_Z + 0.003),
        )
    });
    within.extend(needles);
    let mut commands = car.commands();
    commands.entity(wheel).insert(SteeringWheel);
    for (i, needle) in needles.into_iter().enumerate() {
        commands.entity(needle).insert(Needle(i));
    }
    for one in within {
        commands
            .entity(one)
            .insert((Within, NotShadowCaster, Visibility::Hidden));
    }
}

/// The rim, 1 long from its middle: turned with the front wheels, by at most `most` radians.
pub fn rim(steer: f32, most: f32) -> Transform {
    let turn = (steer * GEARING).clamp(-most, most);
    turned(turn / GEARING).with_scale(Vec3::splat(RIM))
}

/// The steering wheel, when the front wheels point `steer` radians to the right.
fn turned(steer: f32) -> Transform {
    Transform::from_translation(WHEEL)
        .with_rotation(Quat::from_rotation_x(LEAN) * Quat::from_rotation_z(-steer * GEARING))
}

pub fn sit(
    view: Res<View>,
    // Photo mode and the like take the camera out of the car.
    away: Query<(), (With<MainCamera>, With<Fixed>)>,
    mut within: Query<&mut Visibility, With<Within>>,
) {
    let inside = *view == View::Seat && away.is_empty();
    let shown = |yes: bool| {
        if yes {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    };
    for mut part in &mut within {
        part.set_if_neq(shown(inside));
    }
}

pub fn handle(
    drive: Res<Drive>,
    mut wheel: Single<&mut Transform, (With<SteeringWheel>, Without<Needle>)>,
    mut needles: Query<(&Needle, &mut Transform), Without<Body>>,
) {
    let car = &drive.car;
    let steer = (car.wheels[0].steer + car.wheels[1].steer) / 2.0;
    wheel.set_if_neq(turned(steer));
    for (needle, mut at) in &mut needles {
        let now = [car.speed().abs() * 3.6, car.rpm][needle.0];
        at.rotation = Quat::from_rotation_z(-points(now / DIALS[needle.0].1));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wheel_turns_the_way_the_car_does() {
        // To the right, the top of the wheel goes to the right. It faces the driver.
        let top = turned(0.1) * (Vec3::Y * RIM);
        assert!(top.x > WHEEL.x + 0.02 && top.y > WHEEL.y, "{top}");
        assert!((turned(0.0).rotation * Vec3::Z).dot(EYE - WHEEL) > 0.0);
        // Below the eyes: it doesn't hide the road.
        assert!(top.y + 0.02 < EYE.y);
    }

    #[test]
    fn needles_go_from_left_to_right() {
        let tip = |share: f32| Quat::from_rotation_z(-points(share)) * Vec3::Y;
        assert!(tip(0.0).x < 0.0 && tip(1.0).x > 0.0 && tip(0.5).y > 0.99);
        assert!(tip(0.3).x < tip(0.6).x);
    }
}
