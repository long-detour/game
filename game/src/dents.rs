//! Dents, and bumpers that come off. A knock pushes the metal in where it landed, on your car and
//! on the others. R puts you back on the road in a whole car.
//!
//! It costs nothing until something is hit, and then only once: the meshes are bent, not animated.

use crate::{
    drive::{Drive, DriveSet},
    sparks::Sparks,
    traffic::Others,
    world::TheRoad,
};
use bevy::{mesh::VertexAttributeValues, prelude::*};
use car::{Car, Ground, Knock};

pub struct DentsPlugin;

impl Plugin for DentsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Fallen>().add_systems(
            Update,
            (knocks, bend, bumpers, tumble).chain().after(DriveSet),
        );
    }
}

/// On a car: what has happened to it.
#[derive(Component, Default)]
pub struct Battered {
    /// Which of the others; `None` is you.
    pub who: Option<usize>,
    /// Changes when it's another car, or a whole one again.
    life: u32,
    dents: Vec<Dent>,
    /// How much the front and the rear have taken.
    ends: [f32; 2],
    /// The side that was hit last, -1 left, 1 right: there a bumper lets go first.
    side: f32,
    dropped: [bool; 2],
    wait: f32,
    /// Where it scrapes, in the car's frame, and seconds until that's over.
    scrape: (Vec3, f32),
}

impl Battered {
    pub fn who(who: usize) -> Self {
        Self {
            who: Some(who),
            life: u32::MAX,
            ..default()
        }
    }
}

/// On a part of a car that bends with it.
#[derive(Component)]
pub struct Metal {
    /// As it left the factory.
    whole: Handle<Mesh>,
    /// How many of the car's dents it has.
    done: usize,
}

impl Metal {
    pub fn new(whole: Handle<Mesh>) -> Self {
        Self { whole, done: 0 }
    }
}

/// 0 the front one, 1 the rear one. Its mesh is around its own middle.
#[derive(Component)]
pub struct Bumper(pub usize, pub Vec3);

/// A bumper hangs from one end after this much, and falls off after that much.
const HANGS: f32 = 3.0;
const FALLS: f32 = 7.5;
/// Slower knocks than this leave nothing, m/s.
const SCRATCH: f32 = 2.0;
const MOST_DENTS: usize = 24;
/// No part moves farther than this from where it was, metres.
const DEEPEST: f32 = 0.28;

#[derive(Clone, Copy)]
struct Dent {
    at: Vec3,
    push: Vec3,
    depth: f32,
    radius: f32,
}

impl Dent {
    fn new(knock: &Knock) -> Self {
        let depth = ((knock.speed - 1.0) * 0.021).clamp(0.02, 0.25);
        Self {
            at: knock.at,
            push: knock.push,
            depth,
            radius: 0.32 + depth * 1.8,
        }
    }

    /// 1 in the middle, 0 at the edge and outside.
    fn share(&self, p: Vec3) -> f32 {
        let from = p - self.at;
        let deep = from.dot(self.push);
        let across = from - self.push * deep;
        let k = (across.length_squared() + 0.4 * deep * deep) / (self.radius * self.radius);
        (1.0 - k).max(0.0).powi(2)
    }

    /// How far it moves a point. Metal creases, so it isn't a smooth bowl.
    fn moves(&self, p: Vec3) -> Vec3 {
        let share = self.share(p);
        if share == 0.0 {
            return Vec3::ZERO;
        }
        let wave = |a: f32, b: f32, c: f32| (p.x * a + p.y * b + p.z * c).sin();
        let crease = 0.22 * wave(19.0, 11.0, 14.0) + 0.16 * wave(-23.0, 31.0, 17.0);
        let aside = Vec3::new(
            wave(9.0, 21.0, 16.0),
            wave(17.0, -8.0, 22.0),
            wave(-14.0, 19.0, 11.0),
        );
        (self.push * (1.0 + crease) + aside * 0.14) * self.depth * share
    }
}

fn bend_mesh(mesh: &mut Mesh, whole: &Mesh, dents: &[Dent], offset: Vec3) {
    let floats = |mesh: &Mesh, which| match mesh.attribute(which) {
        Some(VertexAttributeValues::Float32x3(v)) => v.clone(),
        _ => vec![],
    };
    let first = floats(whole, Mesh::ATTRIBUTE_POSITION);
    let mut at = floats(mesh, Mesh::ATTRIBUTE_POSITION);
    let mut normals = floats(mesh, Mesh::ATTRIBUTE_NORMAL);
    let mut colours = match mesh.attribute(Mesh::ATTRIBUTE_COLOR) {
        Some(VertexAttributeValues::Float32x4(v)) => v.clone(),
        _ => vec![],
    };
    for dent in dents {
        for (((p, n), c), first) in at
            .iter_mut()
            .zip(&mut normals)
            .zip(&mut colours)
            .zip(&first)
        {
            let here = Vec3::from(*p) + offset;
            let share = dent.share(here);
            if share == 0.0 {
                continue;
            }
            // Where it ends up, from where it once was: what's pressed flat gives no more.
            let first = Vec3::from(*first) + offset;
            let before = here - first;
            let ends = |p: Vec3| (before + dent.moves(p)).clamp_length_max(DEEPEST);
            let moved = ends(here);
            // How the sheet turns there, from how its neighbours move.
            const STEP: f32 = 0.008;
            let slope = |axis: Vec3| axis + (ends(here + axis * STEP) - moved) / STEP;
            let (x, y, z) = (slope(Vec3::X), slope(Vec3::Y), slope(Vec3::Z));
            let turn = Mat3::from_cols(y.cross(z), z.cross(x), x.cross(y));
            let normal = (turn * Vec3::from(*n)).normalize_or(Vec3::from(*n));
            *n = normal.to_array();
            *p = (first + moved - offset).to_array();
            // Scraped and dirty.
            let dull = 1.0 - 0.45 * share * (dent.depth / 0.10).min(1.0);
            for c in &mut c[..3] {
                *c *= dull;
            }
        }
    }
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, at);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
}

/// Takes each car's hardest knock and writes it down.
fn knocks(
    time: Res<Time>,
    mut drive: ResMut<Drive>,
    mut others: ResMut<Others>,
    mut cars: Query<&mut Battered>,
    mut sparks: ResMut<Sparks>,
) {
    for mut hurt in &mut cars {
        let (car, life): (&mut Car, u32) = match hurt.who {
            None => {
                let life = drive.life;
                (&mut drive.bypass_change_detection().car, life)
            }
            Some(who) => {
                let other = &mut others.0.others[who];
                (&mut other.car, other.life)
            }
        };
        if hurt.life != life {
            car.knock = None;
            *hurt = Battered {
                who: hurt.who,
                life,
                ..default()
            };
            continue;
        }
        if hurt.scrape.1 > 0.0 {
            hurt.scrape.1 -= time.delta_secs();
            let (origin, turn) = car.model();
            let arm = turn * hurt.scrape.0;
            let going = car.vel + car.ang.cross(arm);
            if going.length() > 4.0 {
                let floor = car.wheels[0].contact.y;
                let count = (going.length() * 12.0).min(240.0) * time.delta_secs();
                sparks.throw(origin + arm, going, floor, count);
            }
        }
        if hurt.wait > 0.0 {
            hurt.wait -= time.delta_secs();
            continue;
        }
        let Some(knock) = car.knock.take() else {
            continue;
        };
        if knock.speed > 0.15 {
            hurt.scrape = (knock.at, 0.12);
        }
        if knock.speed < SCRATCH {
            continue;
        }
        // Scraping along a rail is a dent every now and then, not one a frame.
        hurt.wait = 0.15;
        if hurt.dents.len() < MOST_DENTS {
            hurt.dents.push(Dent::new(&knock));
        }
        if knock.at.z.abs() > 1.2 {
            hurt.ends[usize::from(knock.at.z > 0.0)] += knock.speed - 1.0;
            hurt.side = if knock.at.x < 0.0 { -1.0 } else { 1.0 };
        }
    }
}

fn bend(
    cars: Query<(&Battered, &Children)>,
    mut metal: Query<(&mut Metal, &mut Mesh3d, Option<&Bumper>)>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    for (hurt, children) in &cars {
        for &child in children {
            let Ok((mut metal, mut shown, bumper)) = metal.get_mut(child) else {
                continue;
            };
            if metal.done > hurt.dents.len() {
                // A whole car again.
                metal.done = 0;
                shown.0 = metal.whole.clone();
            }
            if metal.done == hurt.dents.len() {
                continue;
            }
            let Some(whole) = meshes.get(&metal.whole).cloned() else {
                continue;
            };
            let mut mesh = meshes.get(&shown.0).unwrap_or(&whole).clone();
            let offset = bumper.map_or(Vec3::ZERO, |b| b.1);
            bend_mesh(&mut mesh, &whole, &hurt.dents[metal.done..], offset);
            shown.0 = meshes.add(mesh);
            metal.done = hurt.dents.len();
        }
    }
}

/// Bumpers on the road, oldest first.
#[derive(Resource, Default)]
struct Fallen(Vec<Entity>);

const MOST_FALLEN: usize = 10;

#[derive(Component)]
struct Loose {
    /// How far back its ends reach from its middle: the front one's is positive.
    back: f32,
    vel: Vec3,
    ang: Vec3,
    still: f32,
}

type BumperParts<'a> = (
    &'a Bumper,
    &'a mut Transform,
    &'a mut Visibility,
    &'a Mesh3d,
    &'a MeshMaterial3d<StandardMaterial>,
);

fn bumpers(
    mut commands: Commands,
    time: Res<Time>,
    drive: Res<Drive>,
    others: Res<Others>,
    mut fallen: ResMut<Fallen>,
    mut cars: Query<(&mut Battered, &Transform, &Children)>,
    mut bumpers: Query<BumperParts, Without<Battered>>,
    mut sparks: ResMut<Sparks>,
) {
    for (mut hurt, pose, children) in &mut cars {
        let car = hurt.who.map_or(&drive.car, |who| &others.0.others[who].car);
        for &child in children {
            let Ok((bumper, mut at, mut visible, mesh, material)) = bumpers.get_mut(child) else {
                continue;
            };
            let end = bumper.0;
            let taken = hurt.ends[end];
            visible.set_if_neq(if taken < FALLS {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
            if taken < HANGS {
                at.set_if_neq(Transform::from_translation(bumper.1));
            } else if taken < FALLS {
                // One end holds, the other swings just above the road.
                let shake = (time.elapsed_secs() * 31.0).sin() * (car.speed() / 40.0).min(1.0);
                let turn = Quat::from_rotation_z(hurt.side * (-0.17 + 0.03 * shake));
                let holds = Vec3::X * -hurt.side * 0.8;
                *at = Transform::from_translation(bumper.1 + holds - turn * holds)
                    .with_rotation(turn);
                // Its low end drags every now and then.
                if car.speed() > 5.0 && shake > 0.1 {
                    let end = *pose * at.transform_point(Vec3::X * hurt.side * 0.8);
                    let floor = car.wheels[0].contact.y;
                    let count = car.speed() * 4.0 * time.delta_secs();
                    sparks.throw(end.with_y(floor + 0.03), car.vel, floor, count);
                }
            } else if !hurt.dropped[end] {
                hurt.dropped[end] = true;
                let from = *pose * *at;
                let out = pose.rotation * if end == 0 { Vec3::NEG_Z } else { Vec3::Z };
                let arm = from.translation - car.pos;
                let loose = Loose {
                    back: if end == 0 { 0.35 } else { -0.35 },
                    vel: (car.vel + car.ang.cross(arm)) * 0.8 + out * 1.5 + Vec3::Y * 2.2,
                    ang: car.ang + pose.rotation * Vec3::new(3.0, 1.5 * hurt.side, 2.5),
                    still: 0.0,
                };
                let entity = commands
                    .spawn((loose, from, mesh.clone(), material.clone()))
                    .id();
                fallen.0.push(entity);
                if fallen.0.len() > MOST_FALLEN {
                    commands.entity(fallen.0.remove(0)).despawn();
                }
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

fn tumble(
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
            fallen.0.retain(|e| *e != entity);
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
    use bevy::{asset::RenderAssetUsages, mesh::PrimitiveTopology};

    fn sheet() -> Mesh {
        let (mut at, mut normals) = (vec![], vec![]);
        for i in 0..40 {
            for k in 0..20 {
                at.push([-0.8 + 0.04 * i as f32, 0.2 + 0.03 * k as f32, -2.0]);
                normals.push([0.0, 0.0, -1.0]);
            }
        }
        let colours = vec![[1.0f32; 4]; at.len()];
        Mesh::new(PrimitiveTopology::PointList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
    }

    fn values(mesh: &Mesh, which: bevy::mesh::MeshVertexAttribute) -> Vec<Vec3> {
        match mesh.attribute(which) {
            Some(VertexAttributeValues::Float32x3(v)) => v.iter().map(|v| Vec3::from(*v)).collect(),
            _ => panic!("no such numbers"),
        }
    }

    #[test]
    fn dents_go_in_and_no_deeper_than_they_may() {
        let whole = sheet();
        let mut mesh = whole.clone();
        let hit = |speed| {
            Dent::new(&Knock {
                at: Vec3::new(0.5, 0.5, -2.0),
                push: Vec3::Z,
                speed,
            })
        };
        let (mut deepest, mut shading) = (vec![], vec![]);
        for speed in [3.0, 12.0, 25.0, 25.0, 25.0] {
            bend_mesh(&mut mesh, &whole, &[hit(speed)], Vec3::ZERO);
            let now = values(&mesh, Mesh::ATTRIBUTE_POSITION);
            let was = values(&whole, Mesh::ATTRIBUTE_POSITION);
            let far = |(a, b): (&Vec3, &Vec3)| a.distance(*b);
            deepest.push(now.iter().zip(&was).map(far).fold(0.0, f32::max));
            // The other end of it doesn't notice.
            assert_eq!(now[0], was[0]);
            // The light falls on it as its new shape says.
            let normals = values(&mesh, Mesh::ATTRIBUTE_NORMAL);
            let (mut alike, mut count) = (0.0, 0.0);
            for i in 1..39 {
                for k in 1..19 {
                    let at = |i: usize, k: usize| now[i * 20 + k];
                    let up = at(i, k + 1) - at(i, k - 1);
                    let along = at(i + 1, k) - at(i - 1, k);
                    let n = normals[i * 20 + k];
                    assert!((n.length() - 1.0).abs() < 1e-3);
                    alike += n.dot(up.cross(along).normalize());
                    count += 1.0;
                }
            }
            shading.push(alike / count);
        }
        println!("deepest after each knock: {deepest:.3?} m, shading right: {shading:.3?}");
        // Each dent starts from the last one's light, so it drifts a little where all is crumpled.
        assert!(shading[1] > 0.95 && shading[4] > 0.75);
        assert!(deepest[0] > 0.02 && deepest[0] < 0.08);
        assert!(deepest[1] > 0.15 && deepest[4] <= DEEPEST + 1e-4);
    }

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
