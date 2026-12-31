//! What you see from the driver's seat: the dashboard with its dials, the wheel, and the inside of
//! the roof. Only your own car has them, and only while you sit in it.

use super::{
    Body,
    coupe::{BLACK, surround},
    paint::WARM,
    parts::{Material, Parts},
    shape::{Shape, hex, round},
};
use crate::{
    camera::{Fixed, MainCamera, View},
    drive::Drive,
};
use bevy::{light::NotShadowCaster, prelude::*};
use std::f32::consts::{PI, TAU};

/// The eyes of whoever drives, in the car.
pub const EYE: Vec3 = Vec3::new(-0.33, 1.085, 0.17);

/// The middle of the steering wheel. It leans towards the driver.
const WHEEL: Vec3 = Vec3::new(-0.33, 0.905, -0.10);
const LEAN: f32 = -0.42;
const RIM: f32 = 0.155;
/// How much further the steering wheel turns than the front wheels do.
const GEARING: f32 = 5.0;

/// The dials: what the end of each one stands for, km/h and engine turns a minute.
const DIALS: [(f32, f32); 2] = [(-0.385, 220.0), (-0.275, 8000.0)];
const DIAL: f32 = 0.042;
const DIAL_Y: f32 = 0.965;
const DIAL_Z: f32 = -0.222;
/// From straight down on the left, over the top, to down on the right.
const SWEEP: f32 = 1.5 * PI;

/// Seen from this seat only.
#[derive(Component)]
pub struct Within;
/// Whoever drives. From their own eyes their head isn't there.
#[derive(Component)]
pub struct Driver;
#[derive(Component)]
pub struct SteeringWheel;
#[derive(Component)]
pub struct Needle(usize);

/// Which way a needle points when it shows `share` of its dial: radians to the right of up.
fn points(share: f32) -> f32 {
    SWEEP * (share.clamp(0.0, 1.0) - 0.5)
}

pub fn wheel() -> Shape {
    let mut s = Shape {
        colour: hex(BLACK),
        ..default()
    };
    let at = |turn: f32, r: f32| Vec3::new(r * turn.sin(), r * turn.cos(), 0.0);
    // Made lying down and then stood up: a tube that climbs has a seam where it's steepest.
    // It overlaps itself by a piece at each end.
    let rim: Vec<Vec3> = (-1..=41)
        .map(|i| at(TAU * i as f32 / 40.0, RIM))
        .map(|p| Vec3::new(p.x, 0.0, -p.y))
        .collect();
    s.tube(&rim, 0.0115, 8);
    for corner in s.positions.iter_mut().chain(&mut s.normals) {
        *corner = [corner[0], -corner[2], corner[1]];
    }
    s.ellipsoid(Vec3::ZERO, Vec3::new(0.034, 0.034, 0.014));
    s.colour = hex(0x8d8f92);
    // One sees by them how far it's turned. Two point a little up: the lower half is out of sight.
    for turn in [0.19, 0.5, 0.81] {
        s.tube(&[at(TAU * turn, 0.02), at(TAU * turn, RIM)], 0.006, 6);
    }
    s
}

/// The roof and the pillars from inside, and the dashboard.
pub fn cabin() -> Shape {
    let mut s = Shape {
        colour: hex(0x4a443d),
        ..default()
    };
    surround(&mut s, -0.018);
    s.colour = hex(0x1b1a19);
    // From the windscreen back, over the edge and down: how far, and how high.
    const PROFILE: [(f32, f32); 8] = [
        (0.0, 0.885),
        (0.3, 0.915),
        (0.7, 0.935),
        (0.93, 0.938),
        (0.985, 0.930),
        (1.0, 0.915),
        (0.99, 0.895),
        (0.93, 0.870),
    ];
    const ACROSS: usize = 57;
    s.grid(PROFILE.len(), ACROSS, Vec3::new(0.0, 0.7, -0.45), |r, c| {
        let x = -0.70 + 1.40 * c as f32 / (ACROSS - 1) as f32;
        let (back, y) = PROFILE[r];
        let glass = 0.38 - 1.02 * round(x / 0.735, 5.0);
        // A hood over the dials.
        let hood = 0.088 * round((x + 0.33) / 0.15, 4.0) * f32::from(u8::from((2..6).contains(&r)));
        Vec3::new(x, y + hood, glass + (-0.235 - glass) * back)
    });
    for (x, _) in DIALS {
        s.colour = hex(0x050506);
        s.grid(2, 25, Vec3::new(x, DIAL_Y, -1.0), |r, c| {
            let (sin, cos) = (TAU * c as f32 / 24.0).sin_cos();
            Vec3::new(
                x + r as f32 * DIAL * sin,
                DIAL_Y + r as f32 * DIAL * cos,
                DIAL_Z,
            )
        });
        s.colour = hex(0x77797c);
        let ring: Vec<Vec3> = (0..=24)
            .map(|i| {
                let (sin, cos) = (TAU * i as f32 / 24.0).sin_cos();
                Vec3::new(x + DIAL * sin, DIAL_Y + DIAL * cos, DIAL_Z)
            })
            .collect();
        s.tube(&ring, 0.002, 6);
    }
    s
}

/// The strokes on the dials. They glow a little.
fn strokes() -> Shape {
    let mut s = Shape::default();
    for (x, _) in DIALS {
        for i in 0..=10 {
            let (sin, cos) = points(i as f32 / 10.0).sin_cos();
            let at = |r: f32| Vec3::new(x + r * sin, DIAL_Y + r * cos, DIAL_Z + 0.001);
            let from = if i % 5 == 0 { 0.030 } else { 0.034 };
            s.tube(&[at(from), at(0.038)], 0.0007, 4);
        }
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
    driver: Shape,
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
    let driver = part(driver, matte, Transform::IDENTITY);
    let wheel = part(wheel(), matte, turned(0.0));
    let mut within = vec![
        part(cabin(), matte, Transform::IDENTITY),
        part(strokes(), &glow, Transform::IDENTITY),
    ];
    let needles = DIALS.map(|(x, _)| {
        part(
            needle(),
            &glow,
            Transform::from_xyz(x, DIAL_Y, DIAL_Z + 0.003),
        )
    });
    within.extend(needles);
    let mut commands = car.commands();
    commands.entity(driver).insert(Driver);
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

/// The steering wheel, when the front wheels point `steer` radians to the right.
fn turned(steer: f32) -> Transform {
    Transform::from_translation(WHEEL)
        .with_rotation(Quat::from_rotation_x(LEAN) * Quat::from_rotation_z(-steer * GEARING))
}

pub fn sit(
    view: Res<View>,
    // Photo mode and the like take the camera out of the car.
    away: Query<(), (With<MainCamera>, With<Fixed>)>,
    mut within: Query<&mut Visibility, (With<Within>, Without<Driver>)>,
    mut driver: Single<&mut Visibility, With<Driver>>,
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
    driver.set_if_neq(shown(!inside));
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
