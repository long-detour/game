//! What you see from the driver's seat: the dashboard with its dials, the wheel, and the inside of
//! the roof. Only your own car has them, and only while you sit in it.

use super::{
    Body,
    cabin::{DIAL_Y, DIAL_Z, DIALS, STEEL, points, scales},
    coupe::BLACK,
    model::{Which, chosen, which},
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

/// What's round whoever drives, in the car.
#[derive(Clone, Copy)]
pub struct Seat {
    /// Their eyes, and where their feet would be if they stood up.
    pub eye: Vec3,
    pub feet: Vec3,
    /// The middle of the steering wheel, how far it leans towards them, and how large it is.
    wheel: Vec3,
    lean: f32,
    rim: f32,
    /// The middle of each dial with a needle, speed and revolutions, and what it shows at most: km/h
    /// and turns a minute.
    dials: [(Vec3, f32); 2],
    /// So many times as long as ours.
    needle: f32,
    /// Where each needle points at nothing and at the most, radians to the right of upwards. None:
    /// as on ours.
    sweeps: Option<[[f32; 2]; 2]>,
    /// How far the dials lean back, radians.
    tilt: f32,
    /// How far the knees are bent, radians. In a low car the legs are nearly straight.
    pub knees: f32,
}

/// In the coupe made in code, which others drive too.
pub const OURS: Seat = Seat {
    eye: Vec3::new(-0.33, 1.085, 0.17),
    feet: Vec3::new(-0.33, -0.51, 0.04),
    wheel: Vec3::new(-0.33, 0.905, -0.10),
    lean: -0.42,
    rim: RIM,
    dials: [
        (Vec3::new(DIALS[0].0, DIAL_Y, DIAL_Z + 0.003), DIALS[0].1),
        (Vec3::new(DIALS[1].0, DIAL_Y, DIAL_Z + 0.003), DIALS[1].1),
    ],
    needle: 1.0,
    sweeps: None,
    tilt: 0.0,
    knees: 0.35,
};

/// Its own numbers are miles an hour.
const IRONVALE: Seat = Seat {
    eye: Vec3::new(-0.3635, 0.965, 0.17),
    feet: Vec3::new(-0.3635, -0.63, 0.04),
    wheel: Vec3::new(-0.3635, 0.7085, -0.103),
    lean: -0.452,
    rim: 0.170,
    dials: [
        (Vec3::new(-0.4265, 0.6655, -0.293), 160.0 * 1.609),
        (Vec3::new(-0.287, 0.6655, -0.293), 8000.0),
    ],
    needle: 1.35,
    sweeps: Some([[-2.0944, 2.0944]; 2]),
    tilt: 0.0,
    knees: 0.05,
};

const HOWL: Seat = Seat {
    eye: Vec3::new(-0.3147, 1.0, -0.02),
    feet: Vec3::new(-0.3147, -0.60, -0.12),
    wheel: Vec3::new(-0.3147, 0.766, -0.416),
    lean: -0.2618,
    rim: 0.170,
    dials: [
        (Vec3::new(-0.421, 0.729, -0.539), 240.0),
        (Vec3::new(-0.211, 0.729, -0.539), 8000.0),
    ],
    needle: 1.24,
    // As `tools/dials.py` draws its faces.
    sweeps: Some([[-1.867, 1.856], [-1.826, 2.238]]),
    tilt: 0.265,
    knees: 0.05,
};

/// Its maker's display shows nothing yet.
const RACER: Seat = Seat {
    eye: Vec3::new(-0.35, 0.87, 0.25),
    feet: Vec3::new(-0.35, -0.72, 0.1),
    wheel: Vec3::new(-0.35, 0.625, -0.27),
    lean: -0.3,
    rim: 0.15,
    dials: HOWL.dials,
    needle: 0.0,
    sweeps: None,
    tilt: 0.0,
    knees: 0.05,
};

pub fn seat() -> &'static Seat {
    match which() {
        Which::Ironvale => &IRONVALE,
        Which::Howl => &HOWL,
        Which::Racer => &RACER,
        Which::Ours | Which::Concept => &OURS,
    }
}

const RIM: f32 = 0.155;
/// How much further the steering wheel turns than the front wheels do.
const GEARING: f32 = 5.0;

impl Seat {
    /// Where the lamp of the dials is, before them and a little over them, and what it's aimed at.
    pub fn lamp(&self) -> [Vec3; 2] {
        let middle = self.dials[0].0.midpoint(self.dials[1].0);
        [middle + Vec3::new(0.0, 0.05, 0.10), middle]
    }

    /// The rim, 1 long from its middle: turned with the front wheels, by at most `most` radians.
    pub fn rim(&self, steer: f32, most: f32) -> Transform {
        let turn = (steer * GEARING).clamp(-most, most);
        self.turned(turn / GEARING)
            .with_scale(Vec3::splat(self.rim))
    }

    /// The steering wheel, when the front wheels point `steer` radians to the right.
    fn turned(&self, steer: f32) -> Transform {
        Transform::from_translation(self.wheel).with_rotation(
            Quat::from_rotation_x(self.lean) * Quat::from_rotation_z(-steer * GEARING),
        )
    }

    /// Which way the needle of this dial points, at this share of what it shows at most.
    fn points(&self, dial: usize, share: f32) -> Quat {
        let turn = self.sweeps.map_or_else(
            || points(share),
            |sweeps| {
                let [from, to] = sweeps[dial];
                from + (to - from) * share.clamp(0.0, 1.0)
            },
        );
        Quat::from_rotation_x(-self.tilt) * Quat::from_rotation_z(-turn)
    }
}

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
    let (mut s, at) = (wheel(), OURS.turned(0.0));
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
    parts: &mut Parts,
    glow: Material,
    meshes: &mut Assets<Mesh>,
) {
    let matte = &parts.paints.yours[1].clone();
    let mut part = |shape: Shape, material: &Material, at: Transform| {
        car.spawn((
            Mesh3d(meshes.add(shape.mesh())),
            MeshMaterial3d(material.clone()),
            at,
        ))
        .id()
    };
    let (seat, theirs) = (seat(), parts.steering.take());
    let wheel = part(theirs.unwrap_or_else(wheel), matte, seat.turned(0.0));
    // An artist's dials have their own strokes.
    let mut within = Vec::new();
    if !chosen() {
        within.push(part(scales(), &glow, Transform::IDENTITY));
    }
    let needles = seat.dials.map(|(at, _)| {
        let size = Vec3::new(1.0, seat.needle, 1.0);
        part(
            needle(),
            &glow,
            Transform::from_translation(at).with_scale(size),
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

pub fn sit(
    view: Res<View>,
    // Photo mode and the like take the camera out of the car.
    away: Query<(), (With<MainCamera>, With<Fixed>)>,
    mut within: Query<(&mut Visibility, Option<&SpotLight>), With<Within>>,
) {
    let inside = *view == View::Seat && away.is_empty();
    let shown = |yes: bool| {
        if yes {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    };
    for (mut part, lamp) in &mut within {
        // A lamp that's off would still be worked out for every pixel it could reach.
        let lit = lamp.is_none_or(|lamp| lamp.intensity > 0.0);
        part.set_if_neq(shown(inside && lit));
    }
}

pub fn handle(
    drive: Res<Drive>,
    mut wheel: Single<&mut Transform, (With<SteeringWheel>, Without<Needle>)>,
    mut needles: Query<(&Needle, &mut Transform), Without<Body>>,
) {
    let car = &drive.car;
    let steer = (car.wheels[0].steer + car.wheels[1].steer) / 2.0;
    let seat = seat();
    wheel.set_if_neq(seat.turned(steer));
    for (needle, mut at) in &mut needles {
        let now = [car.speed().abs() * 3.6, car.rpm][needle.0];
        at.rotation = seat.points(needle.0, now / seat.dials[needle.0].1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wheel_turns_the_way_the_car_does() {
        for seat in [OURS, IRONVALE, HOWL] {
            // To the right, the top of the wheel goes to the right. It faces the driver.
            let top = seat.turned(0.1) * (Vec3::Y * seat.rim);
            assert!(top.x > seat.wheel.x + 0.02 && top.y > seat.wheel.y, "{top}");
            assert!((seat.turned(0.0).rotation * Vec3::Z).dot(seat.eye - seat.wheel) > 0.0);
            // Below the eyes: it doesn't hide the road.
            assert!(top.y + 0.02 < seat.eye.y);
        }
    }

    #[test]
    fn needles_go_from_left_to_right() {
        for seat in [OURS, IRONVALE, HOWL] {
            for dial in 0..2 {
                let tip = |share: f32| seat.points(dial, share) * Vec3::Y;
                assert!(tip(0.0).x < 0.0 && tip(1.0).x > 0.0 && tip(0.5).y > 0.9);
                assert!(tip(0.3).x < tip(0.6).x);
            }
        }
    }
}
