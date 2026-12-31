//! Traffic cones, which fly when a car hits them. The car doesn't feel them, so that a crash that's
//! watched again goes the same way.

use super::{
    parts::Parts,
    things::{BLACK, ORANGE, WHITE},
};
use crate::{
    dents::Ears,
    drive::{Drive, DriveSet},
    replay::Tape,
    sound::Around,
    traffic::Others,
    tumble::{Body, Shape},
    world::TheRoad,
};
use bevy::prelude::*;
use car::Car;
use road::{Kind, Placed};
use std::f32::consts::TAU;

pub struct ConesPlugin;

impl Plugin for ConesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (keep_near, stand_again, knock).chain().after(DriveSet),
        );
    }
}

/// How far a cone's middle, where its weight is, stands above the ground.
const MIDDLE: f32 = 0.18;
const TALL: f32 = 0.72;
/// Half its foot, which is square.
const FOOT: f32 = 0.19;

const SHAPE: Shape<5> = Shape {
    corners: [
        Vec3::new(-FOOT, -MIDDLE, -FOOT),
        Vec3::new(FOOT, -MIDDLE, -FOOT),
        Vec3::new(-FOOT, -MIDDLE, FOOT),
        Vec3::new(FOOT, -MIDDLE, FOOT),
        Vec3::new(0.0, TALL - MIDDLE, 0.0),
    ],
    thick: 0.0,
    inertia: 0.05,
    air: 0.025,
};

#[derive(Component)]
struct Cone {
    mile: i64,
    home: Transform,
    /// 0 to 1, for telling one from the next.
    variety: f32,
    /// Since it was hit.
    body: Option<Body>,
}

fn mesh() -> Mesh {
    /// Height above the ground and radius, from the foot up, and the colour from there on.
    const RINGS: [(f32, f32, [f32; 3]); 6] = [
        (0.03, 0.135, ORANGE),
        (0.27, 0.098, WHITE),
        (0.41, 0.077, ORANGE),
        (0.50, 0.063, WHITE),
        (0.59, 0.049, ORANGE),
        (TALL, 0.028, ORANGE),
    ];
    const SIDES: usize = 12;
    let mut parts = Parts::default();
    let foot = Vec3::new(FOOT, 0.0, FOOT);
    let down = Transform::from_xyz(0.0, -MIDDLE, 0.0);
    parts.block(down, -foot, foot.with_y(0.03), BLACK);
    let on = |i: usize, (up, radius, _): (f32, f32, [f32; 3])| {
        let (sin, cos) = (i as f32 / SIDES as f32 * TAU).sin_cos();
        Vec3::new(sin * radius, up, cos * radius)
    };
    for ring in RINGS.windows(2) {
        let (low, high) = (ring[0], ring[1]);
        for i in 0..SIDES {
            let corners = [on(i, low), on(i + 1, low), on(i + 1, high), on(i, high)];
            parts.quad(down, corners, [[0.0; 2]; 4], low.2);
        }
    }
    parts.mesh()
}

fn stand(mile: &Placed) -> impl Iterator<Item = (Transform, f32)> {
    let cones = mile.props().iter().filter(|prop| prop.kind == Kind::Cone);
    cones.map(|prop| {
        let at = mile.origin + prop.pos + Vec3::Y * MIDDLE;
        let turn = Quat::from_rotation_y(prop.yaw + prop.variety - 0.5);
        (
            Transform::from_translation(at).with_rotation(turn),
            prop.variety,
        )
    })
}

/// The cones of the miles around the car. They stand again when it comes back another time.
fn keep_near(
    mut commands: Commands,
    drive: Res<Drive>,
    road: Res<TheRoad>,
    cones: Query<(Entity, &Cone)>,
    mut there: Local<Vec<i64>>,
    mut looks: Local<Option<(Handle<Mesh>, Handle<StandardMaterial>)>>,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
) {
    let wanted = road.0.index_at(drive.s - 300.0)..=road.0.index_at(drive.s + 500.0);
    if there.iter().any(|mile| !wanted.contains(mile)) {
        there.retain(|mile| wanted.contains(mile));
        for (entity, cone) in &cones {
            if !wanted.contains(&cone.mile) {
                commands.entity(entity).despawn();
            }
        }
    }
    for mile in wanted {
        if there.contains(&mile) {
            continue;
        }
        there.push(mile);
        let (mesh, material) = looks.get_or_insert_with(|| {
            let material = StandardMaterial {
                perceptual_roughness: 0.55,
                ..default()
            };
            (meshes.add(mesh()), materials.add(material))
        });
        for (home, variety) in stand(&road.0.placed(mile)) {
            commands.spawn((
                Cone {
                    mile,
                    home,
                    variety,
                    body: None,
                },
                home,
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
            ));
        }
    }
}

/// When a crash is watched again or a mile begun again, they stand where they stood.
fn stand_again(tape: Res<Tape>, mut cones: Query<(&mut Cone, &mut Transform)>) {
    if tape.rewound || tape.restarted {
        for (mut cone, mut at) in &mut cones {
            if cone.body.take().is_some() {
                *at = cone.home;
            }
        }
    }
}

/// What a car does to a cone it touches: how it moves then, and how hard that was in m/s.
fn hit(car: &Car, at: Vec3, body: Body, variety: f32) -> Option<(Body, f32)> {
    /// Half a car, and half a cone.
    const HALF: Vec3 = Vec3::new(1.0, 0.75, 2.3);
    let arm = at - car.pos;
    if arm.length_squared() > HALF.length_squared() {
        return None;
    }
    let local = car.rot.inverse() * arm;
    let inside = HALF - local.abs();
    if inside.min_element() <= 0.0 {
        return None;
    }
    // Out by the shortest way; from the front it slips off to the side it's nearer to.
    let out = if inside.x < inside.z {
        Vec3::X * local.x.signum()
    } else {
        Vec3::new(local.x * 0.45, 0.0, local.z.signum())
    };
    let out = (car.rot * out).with_y(0.0).normalize_or_zero();
    let into = (car.vel + car.ang.cross(arm) - body.vel).dot(out);
    if into <= 0.3 {
        return None;
    }
    let push =
        out * into * (1.1 + 0.2 * variety) + Vec3::Y * into.min(20.0) * (0.12 + 0.14 * variety);
    // It's struck above its middle, so its top goes first.
    let above = Vec3::new(variety - 0.5, 2.0, 0.5 - variety) * 0.04;
    let body = Body {
        vel: body.vel + push,
        ang: body.ang + above.cross(push) / SHAPE.inertia,
        still: 0.0,
    };
    Some((body, into))
}

/// Cars knock them over, and those that were hit tumble until they lie still.
fn knock(
    time: Res<Time>,
    (drive, others, road): (Res<Drive>, Res<Others>, Res<TheRoad>),
    mut around: ResMut<Around>,
    mut cones: Query<(&mut Cone, &mut Transform)>,
) {
    let dt = time.delta_secs();
    if dt == 0.0 {
        return;
    }
    for (mut cone, mut at) in &mut cones {
        let cars = others.0.others.iter().map(|other| &other.car);
        for car in cars.chain([&drive.car]) {
            let before = cone.body.unwrap_or_default();
            let Some((body, hard)) = hit(car, at.translation, before, cone.variety) else {
                continue;
            };
            cone.body = Some(body);
            let (near, right) = Ears::of(&drive).hear(at.translation);
            let smash = &mut around.smash;
            smash.plastic = smash.plastic.max((hard / 15.0).min(1.0) * near);
            smash.right = right;
        }
        if cone.body.is_none_or(|body| body.rests()) {
            continue;
        }
        if let Some(body) = &mut cone.body {
            body.pass(&mut at, &SHAPE, &*road, dt);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tumble::Flat;

    /// Half a metre off the car's middle, at each speed: it flies, and lies still in the end.
    #[test]
    fn a_cone_flies_and_comes_to_rest() {
        for speed in [2.0, 8.0, 22.0, 45.0] {
            let mut car = Car::new(Vec3::ZERO, Vec3::NEG_Z, Vec3::Y);
            car.vel = Vec3::NEG_Z * speed;
            let mut at = Transform::from_xyz(0.5, MIDDLE, -2.2);
            let start = at.translation;
            let (mut body, _) = hit(&car, at.translation, Body::default(), 0.5).expect("a hit");
            let (mut time, mut highest) = (0.0, 0.0f32);
            while !body.rests() {
                body.pass(&mut at, &SHAPE, &Flat, 1.0 / 60.0);
                time += 1.0 / 60.0;
                highest = highest.max(at.translation.y);
                assert!(time < 15.0, "still moving: {body:?}");
            }
            let far = at.translation.distance(start);
            println!("{speed} m/s: {far:.1} m on after {time:.1} s, highest {highest:.1} m");
            assert!(at.translation.y > 0.0 && highest < 3.0 && far < 90.0);
        }
    }

    #[test]
    fn one_that_nobody_touches_stays() {
        let mut car = Car::new(Vec3::ZERO, Vec3::NEG_Z, Vec3::Y);
        car.vel = Vec3::NEG_Z * 20.0;
        let beside = Vec3::new(1.2, MIDDLE, 0.0);
        assert!(hit(&car, beside, Body::default(), 0.5).is_none());
    }
}
