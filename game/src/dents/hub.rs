//! What's left where a wheel came off: the brake's disc, the hub with its bolts, and the arm that
//! broke. Made at the start and drawn only once a wheel is gone, with the paint the tyres have, so
//! that a crash waits for no shader.

use super::Battered;
use crate::car_body::{OtherWheel, Parts, WheelOf, shape::*};
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

#[derive(Resource)]
pub struct Hub(Handle<Mesh>);

impl FromWorld for Hub {
    fn from_world(world: &mut World) -> Self {
        Self(world.resource_mut::<Assets<Mesh>>().add(hub().mesh()))
    }
}

/// On a car: which wheel was here.
#[derive(Component)]
pub struct Bare(usize);

type Wheels = (
    Option<&'static WheelOf>,
    Option<&'static OtherWheel>,
    &'static Transform,
);

/// A hub for each wheel that's gone, and none on a whole car.
pub fn show(
    mut commands: Commands,
    (hub, parts): (Res<Hub>, Res<Parts>),
    cars: Query<(Entity, &Battered, &Children)>,
    wheels: Query<Wheels, Without<Bare>>,
    mut bare: Query<(Entity, &Bare, &mut Transform), Without<Battered>>,
) {
    for (entity, hurt, children) in &cars {
        let mut there = [false; 4];
        for &child in children {
            let Ok((hub, &Bare(i), mut at)) = bare.get_mut(child) else {
                continue;
            };
            there[i] = true;
            if !hurt.gone[i] {
                commands.entity(hub).despawn();
            } else if let Some(place) = place(i, children, &wheels) {
                at.translation = place;
            }
        }
        for i in (0..4).filter(|&i| hurt.gone[i] && !there[i]) {
            let Some(place) = place(i, children, &wheels) else {
                continue;
            };
            // Its face looks right; on the left it is turned round. And it hangs a little.
            let (turn, side) = if i % 2 == 0 { (PI, -1.0) } else { (0.0, 1.0) };
            let hangs = Quat::from_rotation_z(-0.16 * side);
            let hub = commands
                .spawn((
                    Bare(i),
                    Mesh3d(hub.0.clone()),
                    MeshMaterial3d(parts.paints.yours[1].clone()),
                    Transform::from_translation(place)
                        .with_rotation(hangs * Quat::from_rotation_y(turn)),
                ))
                .id();
            commands.entity(entity).add_child(hub);
        }
    }
}

/// Where that wheel would be.
fn place(i: usize, children: &Children, wheels: &Query<Wheels, Without<Bare>>) -> Option<Vec3> {
    wheels
        .iter_many(children)
        .flatten()
        .find(|(yours, theirs, _)| yours.map(|w| w.0).or(theirs.map(|w| w.0)) == Some(i))
        .map(|(_, _, at)| at.translation)
}

/// Looks right, as a rim does.
fn hub() -> Shape {
    let mut hub = Shape {
        colour: steel(0xc4c0b8),
        ..default()
    };
    // The disc, both faces and its edge.
    hub.lathe(
        &[
            (-0.012, 0.080),
            (-0.012, 0.157),
            (0.008, 0.157),
            (0.008, 0.080),
        ],
        40,
    );
    hub.colour = steel(0x6a645e);
    hub.lathe(
        &[
            (0.008, 0.082),
            (0.034, 0.076),
            (0.036, 0.034),
            (0.056, 0.030),
            (0.058, 0.001),
        ],
        24,
    );
    // The carrier behind it.
    hub.lathe(
        &[
            (-0.100, 0.001),
            (-0.100, 0.046),
            (-0.030, 0.060),
            (-0.012, 0.090),
        ],
        20,
    );
    // The caliper, over the disc's rear edge.
    hub.colour = hex(0x2c2a28);
    hub.cuboid(
        Vec3::new(-0.002, 0.030, 0.140),
        Vec3::new(0.036, 0.062, 0.034),
    );
    // Four bolts; one sheared off.
    hub.colour = steel(0x9a958e);
    for i in 0..4 {
        let (sin, cos) = (TAU * (i as f32 + 0.5) / 4.0).sin_cos();
        let (y, z) = (0.055 * cos, 0.055 * sin);
        let long = if i == 2 { 0.042 } else { 0.062 };
        let path = [Vec3::new(0.030, y, z), Vec3::new(long, y, z)];
        hub.tube(&path, 0.006, 8);
    }
    arm(&mut hub);
    hub
}

fn arm(hub: &mut Shape) {
    // The lower arm, broken and bent down, and the brake's hose that hangs.
    hub.colour = steel(0x5c5650);
    let arm = [
        Vec3::new(-0.34, -0.02, 0.05),
        Vec3::new(-0.20, -0.07, 0.03),
        Vec3::new(-0.09, -0.13, 0.00),
        Vec3::new(-0.03, -0.20, -0.02),
    ];
    hub.bar(&arm, 8, |i| Vec2::new(0.016, 0.030 - 0.004 * i as f32));
    hub.colour = rubber(0x101011);
    let hose = [
        Vec3::new(-0.10, 0.05, 0.06),
        Vec3::new(-0.05, -0.02, 0.13),
        Vec3::new(-0.04, -0.12, 0.15),
        Vec3::new(-0.05, -0.19, 0.13),
    ];
    hub.tube(&hose, 0.006, 6);
}
