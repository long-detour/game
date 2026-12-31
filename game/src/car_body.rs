//! The car you see: a small two-door coupe, made in code. No real make.
//!
//! Its origin is on the ground, midway between the axles, and it faces -Z.

mod camper;

use crate::{
    dents::{Battered, Bumper, Metal},
    drive::{Drive, DriveSet},
};
use bevy::{
    asset::RenderAssetUsages,
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use car::WHEEL_RADIUS;
use std::{
    collections::HashMap,
    f32::consts::{FRAC_PI_2, PI, TAU},
};

const HALF_BASE: f32 = 1.275;

const FRONT: f32 = -2.05;
const REAR: f32 = 2.15;
const MID: f32 = (FRONT + REAR) / 2.0;
const HALF_LENGTH: f32 = (REAR - FRONT) / 2.0;
const HALF_WIDTH: f32 = 0.85;
const ARCH: f32 = 0.365;

pub struct CarBodyPlugin;

impl Plugin for CarBodyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn)
            .add_systems(Update, (place, shade, light_up).after(DriveSet));
    }
}

#[derive(Component)]
struct Body;

/// Front left, front right, rear left, rear right.
#[derive(Component)]
struct WheelOf(usize);

fn place(
    drive: Res<Drive>,
    mut body: Single<&mut Transform, (With<Body>, Without<WheelOf>)>,
    mut wheels: Query<(&WheelOf, &mut Transform), Without<Body>>,
) {
    **body = drive.pose();
    for (which, mut transform) in &mut wheels {
        let wheel = drive.car.wheels[which.0];
        transform.translation = wheel.centre;
        transform.rotation =
            Quat::from_rotation_y(-wheel.steer) * Quat::from_rotation_x(-wheel.angle);
    }
}

/// The darkness under a car, where the sky's light doesn't reach. Without it the car floats.
#[derive(Component)]
struct Shade;

fn shade(drive: Res<Drive>, mut shade: Single<(&mut Transform, &mut Visibility), With<Shade>>) {
    let car = &drive.car;
    let grounded = car.wheels.iter().all(|w| w.load > 0.0);
    shade.1.set_if_neq(if grounded {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
    // It lies on the road, however the body leans.
    let [a, b, c, d] = car.wheels.map(|w| w.contact);
    let (ahead, right) = ((a + b - c - d).normalize_or(Vec3::NEG_Z), (b + d - a - c));
    let up = right.cross(ahead).normalize_or(Vec3::Y);
    let pose = drive.pose();
    // The contacts are a step old at most; where the car is comes from its smooth pose.
    let height = (a + b + c + d).dot(up) / 4.0;
    let under = pose.translation + up * (height - pose.translation.dot(up) + 0.02);
    *shade.0 = Transform::from_translation(under).looking_to(ahead, up);
}

fn shade_mesh() -> Mesh {
    let mut shape = Shape::default();
    const RINGS: usize = 10;
    let at = |r: usize, c: usize| {
        let k = r as f32 / (RINGS - 1) as f32;
        let edge = ring(8.0 * c as f32 / 48.0, -2.45, 2.50, 1.22, 3.5);
        Vec3::new(edge.x * k, 0.0, edge.y * k)
    };
    shape.grid(RINGS, 49, Vec3::NEG_Y, at);
    for (i, colour) in shape.colours.iter_mut().enumerate() {
        let k = (i / 49) as f32 / (RINGS - 1) as f32;
        let fade = 1.0 - ((k - 0.45) / 0.55).max(0.0);
        *colour = [0.0, 0.0, 0.0, 0.82 * fade * fade * (3.0 - 2.0 * fade)];
    }
    shape.mesh()
}

/// Two pools of light that run together, from just before the bumper to 24 m ahead.
fn beam_mesh() -> Mesh {
    const LONG: usize = 16;
    const WIDE: usize = 17;
    let mut shape = Shape::default();
    let spot = |r: usize, c: usize| {
        let far = (r as f32 / (LONG - 1) as f32).powf(1.5);
        let side = c as f32 / (WIDE - 1) as f32 * 2.0 - 1.0;
        (far, side)
    };
    shape.grid(LONG, WIDE, Vec3::NEG_Y, |r, c| {
        let (far, side) = spot(r, c);
        Vec3::new(side * (1.3 + 3.2 * far), 0.05, -2.3 - 22.0 * far)
    });
    for (i, colour) in shape.colours.iter_mut().enumerate() {
        let (far, side) = spot(i / WIDE, i % WIDE);
        let across = (1.0 - side * side).powi(2);
        let along = (far * 9.0).min(1.0) * (1.0 - far).powi(2);
        let k = across * along;
        *colour = [k, k, k, 1.0];
    }
    // A halo before each lamp, for whoever comes the other way.
    for x in [-0.59, 0.59] {
        let first = shape.positions.len();
        let middle = Vec3::new(x, 0.605, FRONT - 0.12);
        shape.grid(7, 17, middle + Vec3::Z, |r, c| {
            let (sin, cos) = (TAU * c as f32 / 16.0).sin_cos();
            middle + Vec3::new(cos, sin, 0.0) * 0.10 * r as f32
        });
        for (i, colour) in shape.colours[first..].iter_mut().enumerate() {
            let k = 9.0 * (1.0 - (i / 17) as f32 / 6.0).powi(3);
            *colour = [k, k, k, 1.0];
        }
    }
    shape.mesh()
}

const LENS_GLOW: LinearRgba = LinearRgba::rgb(1.0, 0.85, 0.6);
const TAIL_GLOW: LinearRgba = LinearRgba::rgb(1.0, 0.035, 0.012);
/// How bright, driving and braking. They are never quite dark: it's evening.
const GLASS: [f32; 2] = [0.05, 1.6];
const BULBS: [f32; 2] = [0.9, 9.0];

fn light_up(
    drive: Res<Drive>,
    parts: Res<Parts>,
    mut lamps: Query<(&TailLamp, &mut MeshMaterial3d<StandardMaterial>)>,
    mut lit: Local<Option<bool>>,
) {
    let braking = drive.car.brake > 0.05;
    if *lit == Some(braking) {
        return;
    }
    *lit = Some(braking);
    for (lamp, mut material) in &mut lamps {
        material.0 = parts.tail[lamp.0][usize::from(braking)].clone();
    }
}

/// On your own car's tail lamps: 0 the glass, 1 the bulbs.
#[derive(Component)]
struct TailLamp(usize);

type Material = Handle<StandardMaterial>;

/// The meshes of one car, with what they're made of.
struct Set {
    paint: Handle<Mesh>,
    /// Chrome, seats and seams, lenses.
    fixed: Vec<(Handle<Mesh>, Material)>,
    glass: (Handle<Mesh>, Material),
    /// Glass and bulbs.
    tail: [Handle<Mesh>; 2],
    wheel: [(Handle<Mesh>, Material); 2],
    /// Front and rear.
    bumpers: [(Handle<Mesh>, Material); 2],
}

/// What every car is put together from, yours and the others'.
#[derive(Resource)]
pub struct Parts {
    yours: Set,
    /// Coupe and camper.
    theirs: [Set; 2],
    /// Glass and bulbs, each dark and braking.
    tail: [[Material; 2]; 2],
    shade: (Handle<Mesh>, Material),
    /// The light of the others' headlamps on the road.
    beam: (Handle<Mesh>, Material),
    /// The whole car as one mesh for each paint, and its lamps: for far away.
    far: [Vec<Handle<Mesh>>; 2],
    far_material: Material,
    far_lens: Handle<Mesh>,
    far_bulbs: Handle<Mesh>,
    lens: Material,
    /// The headlamps of your own car, so that they can be switched on.
    pub your_lens: Material,
    paints: Vec<Material>,
}

/// Yours is the first.
const PAINTS: [(f32, f32, f32); 7] = [
    (0.05, 0.30, 0.40),
    (0.42, 0.05, 0.04),
    (0.62, 0.58, 0.48),
    (0.09, 0.16, 0.09),
    (0.55, 0.33, 0.06),
    (0.30, 0.32, 0.34),
    (0.05, 0.06, 0.13),
];

const PAINT_CREAM: Color = Color::srgb(0.80, 0.76, 0.66);

/// Which of `theirs` it is.
fn kind(looks: u32) -> usize {
    usize::from(::traffic::camper(looks))
}

/// Another car on the road, near enough to have wheels that turn.
#[derive(Component)]
pub struct OtherWheel(pub usize);

/// Tail lamps of another car: `lamp` is 0 for the glass, 1 for the bulbs.
#[derive(Component)]
pub struct OtherLamp(pub usize);

impl Parts {
    /// Fills an empty entity with all of a car, `looks` choosing its paint.
    pub fn near(&self, car: &mut ChildSpawnerCommands, looks: u32) {
        let paint = &self.paints[1 + looks as usize % (self.paints.len() - 1)];
        let theirs = &self.theirs[kind(looks)];
        theirs.body(car, paint);
        for i in 0..2 {
            car.spawn((
                OtherLamp(i),
                Metal::new(theirs.tail[i].clone()),
                Mesh3d(theirs.tail[i].clone()),
                MeshMaterial3d(self.tail[i][0].clone()),
            ));
        }
        for i in 0..4 {
            car.spawn((OtherWheel(i), Transform::default(), Visibility::default()))
                .with_children(|wheel| theirs.wheel(wheel, i));
        }
    }

    /// The same in three pieces, without moving parts.
    pub fn far(&self, car: &mut ChildSpawnerCommands, looks: u32) {
        let far = &self.far[kind(looks)];
        let mesh = &far[looks as usize % far.len()];
        car.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(self.far_material.clone()),
        ));
        for (mesh, material) in [
            (&self.far_lens, &self.lens),
            (&self.far_bulbs, &self.tail[1][0]),
        ] {
            car.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                NotShadowCaster,
            ));
        }
    }

    pub fn lamp(&self, lamp: usize, braking: bool) -> Material {
        self.tail[lamp][usize::from(braking)].clone()
    }

    /// Lights the others' lamps for the night, 0 to 1, and all tail lamps with them.
    pub fn light(&self, materials: &mut Assets<StandardMaterial>, night: f32) {
        let mut glow = |material: &Material, glow: LinearRgba| {
            if let Some(mut material) = materials.get_mut(material) {
                material.emissive = glow;
            }
        };
        let on = (night / 0.5).clamp(0.0, 1.0);
        glow(&self.lens, LENS_GLOW * (0.7 + 40.0 * on));
        for (lamp, idle, lit) in [(0, GLASS[0], 0.35), (1, BULBS[0], 3.0)] {
            glow(&self.tail[lamp][0], TAIL_GLOW * (idle + (lit - idle) * on));
        }
        if let Some(mut beam) = materials.get_mut(&self.beam.1) {
            beam.base_color = Color::linear_rgb(0.20 * on, 0.165 * on, 0.11 * on);
        }
    }

    pub fn beam(&self) -> impl Bundle {
        (
            Mesh3d(self.beam.0.clone()),
            MeshMaterial3d(self.beam.1.clone()),
            NotShadowCaster,
        )
    }

    pub fn shade(&self) -> impl Bundle {
        (
            Mesh3d(self.shade.0.clone()),
            MeshMaterial3d(self.shade.1.clone()),
            NotShadowCaster,
        )
    }
}

impl Set {
    fn body(&self, car: &mut ChildSpawnerCommands, paint: &Material) {
        let mut part = |mesh: &Handle<Mesh>, material: &Material, at: Vec3| {
            car.spawn((
                Metal::new(mesh.clone()),
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(at),
            ))
            .id()
        };
        part(&self.paint, paint, Vec3::ZERO);
        for (mesh, material) in &self.fixed {
            part(mesh, material, Vec3::ZERO);
        }
        let bumpers = [0, 1].map(|end| {
            let (mesh, material) = &self.bumpers[end];
            (part(mesh, material, BUMPERS[end]), end)
        });
        for (entity, end) in bumpers {
            car.commands()
                .entity(entity)
                .insert(Bumper(end, BUMPERS[end]));
        }
        car.spawn((
            Metal::new(self.glass.0.clone()),
            Mesh3d(self.glass.0.clone()),
            MeshMaterial3d(self.glass.1.clone()),
            NotShadowCaster,
        ));
    }

    fn wheel(&self, wheel: &mut ChildSpawnerCommands, i: usize) {
        // The rim's face looks right; on the left it is turned round.
        let turn = if i.is_multiple_of(2) { PI } else { 0.0 };
        let side = Transform::from_rotation(Quat::from_rotation_y(turn));
        for (mesh, material) in &self.wheel {
            wheel.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()), side));
        }
    }
}

fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Metal flakes under a clear, glossy coat.
    let paints = PAINTS
        .map(|(r, g, b)| {
            materials.add(StandardMaterial {
                base_color: Color::srgb(r, g, b),
                perceptual_roughness: 0.38,
                metallic: 0.45,
                clearcoat: 1.0,
                clearcoat_perceptual_roughness: 0.06,
                ..default()
            })
        })
        .to_vec();
    let chrome = materials.add(StandardMaterial {
        base_color: Color::srgb(0.80, 0.80, 0.81),
        perceptual_roughness: 0.18,
        metallic: 1.0,
        ..default()
    });
    // Rubber, seats, seams, the number plate: the colours are in the mesh.
    let matte = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.8,
        reflectance: 0.25,
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    let glass = materials.add(StandardMaterial {
        base_color: Color::srgba(0.03, 0.04, 0.045, 0.55),
        perceptual_roughness: 0.06,
        reflectance: 0.6,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    let mut lamps = |r: f32, g: f32, b: f32, rough: f32, glow: [f32; 2]| {
        glow.map(|glow| {
            materials.add(StandardMaterial {
                base_color: Color::srgb(r, g, b),
                perceptual_roughness: rough,
                emissive: TAIL_GLOW * glow,
                ..default()
            })
        })
    };
    let tail = [
        lamps(0.30, 0.012, 0.010, 0.12, GLASS),
        lamps(0.45, 0.02, 0.015, 0.3, BULBS),
    ];
    let lens = materials.add(StandardMaterial {
        base_color: Color::srgb(0.75, 0.75, 0.72),
        perceptual_roughness: 0.1,
        emissive: LENS_GLOW * 0.7,
        ..default()
    });

    let shapes = build();
    let camper = camper::build();
    let (tyre, rim) = wheel();
    let far = [&shapes, &camper].map(|shapes| {
        let paints = PAINTS[1..].iter();
        paints
            .map(|&(r, g, b)| meshes.add(whole(shapes, &tyre, &rim, Color::srgb(r, g, b))))
            .collect()
    });
    let your_lens = {
        let same = materials.get(&lens).unwrap().clone();
        materials.add(same)
    };
    let cream = {
        let mut same = materials.get(&paints[0]).unwrap().clone();
        same.base_color = PAINT_CREAM;
        same.metallic = 0.0;
        materials.add(same)
    };
    let mut set = |shapes: &Shapes, simpler: Option<f32>, lens: &Material| {
        let mut add = |shape: &Shape| {
            let shape = simpler.map_or_else(|| shape.clone(), |size| shape.simpler(size));
            meshes.add(shape.mesh())
        };
        let mut fixed = vec![
            (add(&shapes.chrome), chrome.clone()),
            (add(&shapes.matte), matte.clone()),
            (add(&shapes.lens), lens.clone()),
        ];
        if !shapes.cream.positions.is_empty() {
            fixed.push((add(&shapes.cream), cream.clone()));
        }
        Set {
            paint: add(&shapes.paint),
            fixed,
            glass: (add(&shapes.glass), glass.clone()),
            tail: [add(&shapes.tail), add(&shapes.bulbs)],
            wheel: [(add(&tyre), matte.clone()), (add(&rim), chrome.clone())],
            bumpers: [0, 1].map(|i| (add(&shapes.bumpers[i]), chrome.clone())),
        }
    };
    let yours = set(&shapes, None, &your_lens);
    let theirs = [&shapes, &camper].map(|shapes| set(shapes, Some(CLOSE_BY), &lens));
    let far_bulbs = meshes.add(shapes.bulbs.simpler(0.03).mesh());
    let far_lens = meshes.add(shapes.lens.simpler(0.05).mesh());
    let parts = Parts {
        yours,
        theirs,
        tail,
        beam: (
            meshes.add(beam_mesh()),
            materials.add(StandardMaterial {
                base_color: Color::BLACK,
                unlit: true,
                alpha_mode: AlphaMode::Add,
                depth_bias: 30.0,
                ..default()
            }),
        ),
        shade: (
            meshes.add(shade_mesh()),
            materials.add(StandardMaterial {
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                depth_bias: 20.0,
                ..default()
            }),
        ),
        far,
        far_material: materials.add(StandardMaterial {
            perceptual_roughness: 0.4,
            ..default()
        }),
        far_lens,
        far_bulbs,
        lens,
        your_lens,
        paints,
    };
    commands
        .spawn((
            Body,
            Battered::default(),
            Name::new("car"),
            Transform::default(),
            Visibility::default(),
        ))
        .with_children(|car| {
            parts.yours.body(car, &parts.paints[0]);
            for i in 0..2 {
                car.spawn((
                    TailLamp(i),
                    Metal::new(parts.yours.tail[i].clone()),
                    Mesh3d(parts.yours.tail[i].clone()),
                    MeshMaterial3d(parts.tail[i][0].clone()),
                ));
            }
            for i in 0..4 {
                car.spawn((WheelOf(i), Transform::default(), Visibility::default()))
                    .with_children(|wheel| parts.yours.wheel(wheel, i));
            }
        });
    commands.spawn((Shade, parts.shade()));
    commands.insert_resource(parts);
}

/// How coarse the others are, metres: near you, and far away.
const CLOSE_BY: f32 = 0.035;
const FAR: f32 = 0.15;

/// A car as one mesh, for far away: its colours are in the mesh.
fn whole(shapes: &Shapes, tyre: &Shape, rim: &Shape, paint: Color) -> Mesh {
    let mut all = Shape::default();
    let grey = |g: f32| LinearRgba::rgb(g, g, g);
    let mut join = |shape: &Shape, tint: LinearRgba, at: Transform| {
        let shape = &shape.simpler(FAR);
        let first = all.positions.len() as u32;
        for (p, n) in shape.positions.iter().zip(&shape.normals) {
            all.positions
                .push(at.transform_point(Vec3::from(*p)).to_array());
            all.normals.push((at.rotation * Vec3::from(*n)).to_array());
        }
        all.colours.extend(
            shape
                .colours
                .iter()
                .map(|c| [c[0] * tint.red, c[1] * tint.green, c[2] * tint.blue, 1.0]),
        );
        all.indices.extend(shape.indices.iter().map(|i| i + first));
    };
    let here = Transform::IDENTITY;
    join(&shapes.paint, paint.to_linear(), here);
    join(&shapes.chrome, grey(0.35), here);
    for (bumper, at) in shapes.bumpers.iter().zip(BUMPERS) {
        join(bumper, grey(0.35), Transform::from_translation(at));
    }
    join(&shapes.matte, grey(1.0), here);
    join(&shapes.cream, PAINT_CREAM.to_linear(), here);
    join(&shapes.glass, grey(0.02), here);
    join(&shapes.tail, LinearRgba::rgb(0.35, 0.01, 0.01), here);
    for i in 0..4 {
        let x = if i % 2 == 0 { -car::TRACK } else { car::TRACK } / 2.0;
        let z = if i < 2 { -HALF_BASE } else { HALF_BASE };
        let turn = if i % 2 == 0 { PI } else { 0.0 };
        let at = Transform::from_xyz(x, WHEEL_RADIUS, z).with_rotation(Quat::from_rotation_y(turn));
        join(tyre, grey(1.0), at);
        join(rim, grey(0.3), at);
    }
    all.mesh()
}

// ---------------------------------------------------------------------------------------------
// The shape. `x` is always the right half; the left is its mirror.

/// 1 inside, falling to 0 at the ends of -1..1: how a panel rounds off. A higher `n` is boxier.
fn round(u: f32, n: f32) -> f32 {
    (1.0 - u.abs().min(1.0).powf(n)).max(0.0).powf(1.0 / n)
}

/// A smooth curve through points, sorted by their first number.
fn curve(points: &[(f32, f32)], x: f32) -> f32 {
    let last = points.len() - 1;
    if x <= points[0].0 {
        return points[0].1;
    }
    if x >= points[last].0 {
        return points[last].1;
    }
    let i = points.iter().rposition(|p| p.0 <= x).unwrap().min(last - 1);
    let slope = |i: usize| {
        let (a, b) = (points[i.saturating_sub(1)], points[(i + 1).min(last)]);
        (b.1 - a.1) / (b.0 - a.0)
    };
    let ((x0, y0), (x1, y1)) = (points[i], points[i + 1]);
    let w = x1 - x0;
    let t = (x - x0) / w;
    let (t2, t3) = (t * t, t * t * t);
    y0 * (2.0 * t3 - 3.0 * t2 + 1.0)
        + slope(i) * w * (t3 - 2.0 * t2 + t)
        + y1 * (3.0 * t2 - 2.0 * t3)
        + slope(i + 1) * w * (t3 - t2)
}

const PLAN: f32 = 5.0;
const SECTION: f32 = 3.0;
/// The height the nose and the tail close at.
const CLOSE: f32 = 0.53;

fn along(z: f32) -> f32 {
    ((z - MID) / HALF_LENGTH).clamp(-1.0, 1.0)
}

fn half_width(z: f32) -> f32 {
    let u = along(z);
    (HALF_WIDTH - 0.05 * u.powi(4)) * round(u, PLAN)
}

fn closing(z: f32, y: f32) -> f32 {
    CLOSE + (y - CLOSE) * round(along(z), 13.0)
}

/// Bonnet, belt and boot along the middle.
fn top(z: f32) -> f32 {
    let line = [
        (-2.05, 0.735),
        (-1.7, 0.80),
        (-1.2, 0.855),
        (-0.6, 0.90),
        (0.4, 0.90),
        (1.3, 0.90),
        (1.8, 0.875),
        (2.15, 0.835),
    ];
    closing(z, curve(&line, z))
}

/// Where the flank ends and the shoulder begins.
fn shoulder(z: f32) -> f32 {
    let line = [
        (-2.05, 0.60),
        (-1.65, 0.69),
        (-1.2, 0.72),
        (1.2, 0.73),
        (1.75, 0.71),
        (2.15, 0.64),
    ];
    closing(z, curve(&line, z))
}

fn sill(z: f32) -> f32 {
    closing(
        z,
        curve(&[(-2.05, 0.31), (-1.6, 0.24), (1.6, 0.24), (2.15, 0.33)], z),
    )
}

/// How far from the nearer wheel's centre, seen from the side.
fn from_wheel(z: f32, y: f32) -> f32 {
    Vec2::new(z.abs() - HALF_BASE, y - WHEEL_RADIUS).length()
}

/// The flank's lower edge: the sill, or the wheel arch over it.
fn lower_edge(z: f32) -> f32 {
    let off = z.abs() - HALF_BASE;
    let arch = WHEEL_RADIUS + (ARCH * ARCH - off * off).max(0.0).sqrt();
    if off.abs() < ARCH {
        arch.max(sill(z))
    } else {
        sill(z)
    }
}

fn flank_x(z: f32, y: f32) -> f32 {
    let under = ((shoulder(z) - y) / 0.45).max(0.0);
    let flare = 0.022 * (-((from_wheel(z, y) - ARCH).max(0.0) / 0.06).powi(2)).exp();
    half_width(z) * (1.0 - 0.075 * under * under) + flare * round(along(z), 13.0)
}

fn flank(z: f32, y: f32) -> Vec3 {
    Vec3::new(flank_x(z, y), y, z)
}

/// The bonnet's raised middle: 0 beside it, 14 mm on it. Its edges catch the light.
fn bulge(z: f32, x: f32) -> f32 {
    let step = |from: f32, to: f32, v: f32| {
        let t = ((v - from) / (to - from)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    // Wider towards the windscreen.
    let edge = 0.25 + 0.05 * (z + 1.9).max(0.0);
    0.014
        * step(edge + 0.035, edge - 0.035, x.abs())
        * step(-1.93, -1.70, z)
        * step(-0.55, -0.68, z)
}

/// The bonnet, the boot lid and the shoulders: 0 is the flank, 1 the middle of the car.
fn deck(z: f32, k: f32) -> Vec3 {
    let (sin, cos) = (k * FRAC_PI_2).sin_cos();
    let (low, high) = (shoulder(z), top(z));
    let x = flank_x(z, low) * cos.max(0.0).powf(2.0 / SECTION);
    let y = low + (high - low) * sin.powf(2.0 / SECTION);
    Vec3::new(x, y + bulge(z, x), z)
}

/// A point on the deck by its `x`.
fn deck_at(z: f32, x: f32) -> Vec3 {
    let (low, high) = (shoulder(z), top(z));
    let k = round(x / flank_x(z, low).max(0.01), SECTION);
    Vec3::new(x, low + (high - low) * k + bulge(z, x), z)
}

/// The middle of the right headlight's glass.
pub fn headlight() -> Vec3 {
    Vec3::new(0.59, 0.605, skin_z(true, 0.52, 0.605) - 0.008)
}

/// Where a line along the car at `x` and `y` leaves it.
fn skin_z(front: bool, x: f32, y: f32) -> f32 {
    let inside = |z: f32| {
        let (low, high) = (shoulder(z), top(z));
        let wide = if y < low {
            flank_x(z, y)
        } else {
            flank_x(z, low) * round((y - low) / (high - low).max(1e-4), SECTION)
        };
        y > sill(z) && y < high && x.abs() < wide
    };
    let (mut near, mut far) = (0.0, if front { FRONT } else { REAR });
    for _ in 0..24 {
        let half = (near + far) / 2.0;
        if inside(half) {
            near = half
        } else {
            far = half
        }
    }
    near
}

/// The cabin's wall. `p` goes once round it, 0..8: 0 the middle of the windscreen, 2 of the right
/// side, 4 of the rear window, 6 of the left side. `t` goes from the belt, 0, to the roof, 1.
fn cabin(p: f32, t: f32) -> Vec3 {
    let front = -0.66 + 0.64 * t - 0.05 * t * t;
    let back = 1.42 - 0.62 * t - 0.06 * t * t;
    let wide = 0.735 - 0.145 * t + 0.02 * (PI * t).sin();
    let n = 5.0 - t;
    ring(p, front, back, wide, n)
        .extend(0.865 + 0.355 * t)
        .xzy()
}

/// A rounded rectangle, as (x, z).
fn ring(p: f32, front: f32, back: f32, wide: f32, n: f32) -> Vec2 {
    let (mid, half) = ((front + back) / 2.0, (back - front) / 2.0);
    let corner = 0.5f32.powf(1.0 / n);
    let p = (p + 1.0).rem_euclid(8.0);
    let side = (p / 2.0).floor();
    let a = (p - 2.0 * side - 1.0) * corner;
    let b = round(a, n);
    let (x, z) = match side as i32 {
        0 => (a, -b),
        1 => (b, a),
        2 => (-a, b),
        _ => (-b, -a),
    };
    Vec2::new(x * wide, mid + z * half)
}

fn roof(p: f32, k: f32) -> Vec3 {
    let (sin, cos) = (k * FRAC_PI_2).sin_cos();
    let edge = cabin(p, 1.0);
    let middle = Vec3::new(0.0, edge.y, (cabin(0.0, 1.0).z + cabin(4.0, 1.0).z) / 2.0);
    let mut at = middle.lerp(edge, cos.max(0.0).powf(2.0 / 2.6));
    at.y += 0.062 * sin.powf(2.0 / 2.6);
    at
}

/// The windows: where round the cabin, and how high.
const WINDOWS: [([f32; 2], [f32; 2]); 6] = [
    ([-0.93, 0.93], [0.07, 0.95]),
    ([1.12, 2.04], [0.10, 0.93]),
    ([2.12, 2.72], [0.10, 0.93]),
    ([3.10, 4.90], [0.09, 0.93]),
    ([5.28, 5.88], [0.10, 0.93]),
    ([5.96, 6.88], [0.10, 0.93]),
];

#[derive(Default)]
struct Shapes {
    paint: Shape,
    chrome: Shape,
    matte: Shape,
    glass: Shape,
    tail: Shape,
    bulbs: Shape,
    lens: Shape,
    /// The second colour of a camper.
    cream: Shape,
    /// Front and rear, each around its own middle, [`BUMPERS`].
    bumpers: [Shape; 2],
}

const BUMPERS: [Vec3; 2] = [
    Vec3::new(0.0, 0.425, FRONT - 0.045),
    Vec3::new(0.0, 0.445, REAR + 0.045),
];

const BLACK: u32 = 0x0a0a0b;
const SEAM: u32 = 0x040607;
const SEAT: u32 = 0x3a2418;

fn build() -> Shapes {
    let mut s = Shapes::default();
    let centre = Vec3::new(0.0, 0.55, 0.0);

    // Along the car: even steps, closer round the arches and at both ends.
    let mut zs: Vec<f32> = (0..=40).map(|i| -1.95 + 0.1 * i as f32).collect();
    for axle in [-HALF_BASE, HALF_BASE] {
        zs.retain(|z| (z - axle).abs() > ARCH + 0.02);
        // Even steps round the arch, so that its sides are as smooth as its top.
        zs.extend((0..=28).map(|i| axle - ARCH * (PI * i as f32 / 28.0).cos()));
        zs.extend([axle - ARCH - 0.03, axle + ARCH + 0.03]);
    }
    zs.retain(|z| along(*z).abs() < 0.93);
    for w in [
        0.995, 0.98, 0.95, 0.91, 0.86, 0.80, 0.72, 0.62, 0.48, 0.32, 0.16, 0.0,
    ] {
        let u = round(w, PLAN);
        zs.extend([MID - HALF_LENGTH * u, MID + HALF_LENGTH * u]);
    }
    zs.extend([MID - HALF_LENGTH * 0.935, MID + HALF_LENGTH * 0.935]);
    zs.sort_by(f32::total_cmp);
    zs.dedup_by(|a, b| (*a - *b).abs() < 1e-6);

    // The skin from the sill to the middle, in one go so that the light runs over it unbroken.
    const FLANK: usize = 9;
    const DECK: usize = 40;
    let skin = |row: usize, col: usize| {
        let z = zs[col];
        if row <= FLANK {
            let low = lower_edge(z).min(shoulder(z));
            flank(z, low + (shoulder(z) - low) * row as f32 / FLANK as f32)
        } else {
            deck(z, (row - FLANK) as f32 / DECK as f32)
        }
    };
    let rows = FLANK + DECK + 1;
    for mirror in [1.0, -1.0] {
        let flip = Vec3::new(mirror, 1.0, 1.0);
        s.paint
            .grid(rows, zs.len(), centre, |r, c| skin(r, c) * flip);

        // Into the wheel arch, and the black inside it.
        for axle in [-HALF_BASE, HALF_BASE] {
            let edge = |c: usize| {
                let (sin, cos) = (PI * c as f32 / 24.0).sin_cos();
                flank(axle - ARCH * cos, WHEEL_RADIUS - 0.06 + (ARCH + 0.06) * sin)
            };
            s.matte.colour = hex(BLACK);
            s.matte.grid(2, 25, Vec3::new(0.0, 2.0, axle), |r, c| {
                let mut at = edge(c);
                at.x = if r == 0 { at.x - 0.004 } else { 0.48 };
                at * flip
            });
        }
        // The sill's black lower edge, between the wheels.
        s.matte.grid(2, 12, centre, |r, c| {
            let z = -0.90 + 1.80 * c as f32 / 11.0;
            let y = 0.235 + 0.05 * r as f32;
            (flank(z, y) + Vec3::X * 0.004) * flip
        });
        details(&mut s, flip);
    }
    // The skin runs to a point in the very middle of the nose and the tail; this closes it.
    for z in [FRONT + 0.012, REAR - 0.012] {
        s.paint
            .cuboid(Vec3::new(0.0, 0.575, z), Vec3::new(0.36, 0.23, 0.022));
    }
    // The underside, and what fills the arches.
    s.matte.colour = hex(BLACK);
    s.matte
        .cuboid(Vec3::new(0.0, 0.50, 0.0), Vec3::new(0.96, 0.46, 3.3));
    s.matte
        .cuboid(Vec3::new(0.0, 0.30, 0.0), Vec3::new(1.56, 0.12, 1.75));
    // What lies under the windows is dark: the deck runs on through the cabin.
    s.matte.colour = hex(0x15100d);
    s.matte.grid(2, 24, centre, |r, c| {
        let p = 8.0 * c as f32 / 23.0;
        let mut at = cabin(p, 0.0);
        if r == 1 {
            at = Vec3::new(0.0, at.y, 0.38);
        }
        at.y = 0.912;
        at
    });

    cabin_walls(&mut s);
    inside(&mut s);
    ends(&mut s);
    s
}

fn cabin_walls(s: &mut Shapes) {
    let middle = Vec3::new(0.0, 0.9, 0.38);
    let patch = |shape: &mut Shape, p: [f32; 2], t: [f32; 2], push: f32| {
        let steps = (((p[1] - p[0]) * 14.0) as usize).max(2);
        shape.grid(9, steps + 1, middle, |r, c| {
            let p = p[0] + (p[1] - p[0]) * c as f32 / steps as f32;
            let t = t[0] + (t[1] - t[0]) * r as f32 / 8.0;
            let at = cabin(p, t);
            at + (at - Vec3::new(0.0, at.y, 0.38)).normalize() * push
        });
    };
    let mut from = WINDOWS[5].0[1] - 8.0;
    for (p, t) in WINDOWS {
        // The pillar before it, the strips under and over it, the glass, and a chrome edge.
        patch(&mut s.paint, [from, p[0]], [0.0, 1.0], 0.0);
        patch(&mut s.paint, p, [0.0, t[0]], 0.0);
        patch(&mut s.paint, p, [t[1], 1.0], 0.0);
        patch(&mut s.glass, p, t, -0.006);
        from = p[1];

        let mut path = Vec::new();
        for i in 0..80 {
            let k = i as f32 / 20.0;
            let (a, b) = match i / 20 {
                0 => (k, 0.0),
                1 => (1.0, k - 1.0),
                2 => (3.0 - k, 1.0),
                _ => (0.0, 4.0 - k),
            };
            path.push(cabin(p[0] + (p[1] - p[0]) * a, t[0] + (t[1] - t[0]) * b));
        }
        path.push(path[0]);
        s.chrome.tube(&path, 0.009, 6);
    }
    s.paint.grid(13, 97, middle, |r, c| {
        roof(8.0 * c as f32 / 96.0, r as f32 / 12.0)
    });
}

/// Seams, handles, mirrors: what tells you how big the car is.
fn details(s: &mut Shapes, flip: Vec3) {
    s.matte.colour = hex(SEAM);
    let line = |from: f32, to: f32, at: &dyn Fn(f32) -> Vec3| -> Vec<Vec3> {
        (0..=24)
            .map(|i| at(from + (to - from) * i as f32 / 24.0) * flip)
            .collect()
    };
    // The door.
    for z in [-0.52, 0.66] {
        s.matte
            .tube(&line(0.29, shoulder(z), &|y| flank(z, y)), 0.0035, 4);
        s.matte.tube(&line(0.0, 0.42, &|k| deck(z, k)), 0.0035, 4);
    }
    s.matte
        .tube(&line(-0.52, 0.66, &|z| flank(z, 0.29)), 0.0035, 4);
    // Bonnet and boot lid.
    for (from, to) in [(-0.66, -1.86), (1.46, 1.98)] {
        s.matte
            .tube(&line(from, to, &|z| deck_at(z, 0.60)), 0.0035, 4);
        s.matte
            .tube(&line(0.0, 0.60, &|x| deck_at(to, x)), 0.0035, 4);
    }
    // A thin chrome line along the flank.
    let strip = |z: f32| flank(z, 0.655) + Vec3::X * 0.002;
    s.chrome.tube(&line(-0.86, 0.86, &strip), 0.007, 6);
    // The door handle and the mirror.
    let handle = |z: f32| flank(z, 0.70) + Vec3::X * 0.022;
    s.chrome.tube(&line(0.46, 0.60, &handle), 0.009, 6);
    let foot = deck_at(-0.42, 0.745);
    s.chrome.tube(
        &[foot * flip, (foot + Vec3::new(0.075, 0.085, 0.0)) * flip],
        0.008,
        6,
    );
    s.chrome.ellipsoid(
        (foot + Vec3::new(0.095, 0.115, 0.0)) * flip,
        Vec3::new(0.072, 0.045, 0.034),
    );
}

fn inside(s: &mut Shapes) {
    s.matte.colour = hex(SEAT);
    for x in [-0.33, 0.33] {
        s.matte
            .ellipsoid(Vec3::new(x, 0.90, 0.34), Vec3::new(0.22, 0.20, 0.07));
        s.matte
            .ellipsoid(Vec3::new(x, 1.10, 0.37), Vec3::new(0.115, 0.055, 0.04));
    }
    s.matte
        .ellipsoid(Vec3::new(0.0, 0.88, 0.98), Vec3::new(0.52, 0.11, 0.09));
    // Whoever drives: a head and shoulders, enough for a shape behind the glass.
    s.matte.colour = hex(0x2b3138);
    s.matte
        .ellipsoid(Vec3::new(-0.33, 0.86, 0.20), Vec3::new(0.21, 0.13, 0.10));
    s.matte.colour = hex(0x6b4836);
    s.matte
        .ellipsoid(Vec3::new(-0.33, 1.05, 0.17), Vec3::new(0.075, 0.105, 0.09));
    s.matte.colour = hex(0x1c1410);
    s.matte.ellipsoid(
        Vec3::new(-0.33, 1.085, 0.19),
        Vec3::new(0.082, 0.082, 0.092),
    );
    s.matte.colour = hex(BLACK);
    s.matte
        .ellipsoid(Vec3::new(0.0, 0.89, -0.42), Vec3::new(0.60, 0.05, 0.14));
    // On the left, as where the traffic keeps right.
    let ring: Vec<Vec3> = (0..=24)
        .map(|i| {
            let (sin, cos) = (TAU * i as f32 / 24.0).sin_cos();
            Vec3::new(-0.33 + 0.18 * cos, 0.93 + 0.165 * sin, -0.12 - 0.06 * sin)
        })
        .collect();
    s.matte.tube(&ring, 0.013, 6);
    s.chrome
        .ellipsoid(Vec3::new(0.0, 1.165, -0.10), Vec3::new(0.10, 0.028, 0.012));
}

/// Nose and tail: grille, lamps, bumpers, plate, exhaust.
fn ends(s: &mut Shapes) {
    // A patch of the nose or tail, a little proud of it.
    let panel = |shape: &mut Shape, front: bool, x: [f32; 2], y: [f32; 2], proud: f32| {
        let out = if front { -proud } else { proud };
        let centre = Vec3::new(0.0, 0.6, 0.0);
        let edge = |x: f32, y: f32| Vec3::new(x, y, skin_z(front, x, y) + out);
        shape.grid(5, 13, centre, |r, c| {
            edge(
                x[0] + (x[1] - x[0]) * c as f32 / 12.0,
                y[0] + (y[1] - y[0]) * r as f32 / 4.0,
            )
        });
        let mut path = Vec::new();
        for i in 0..=8 {
            path.push(edge(x[0] + (x[1] - x[0]) * i as f32 / 8.0, y[0]));
        }
        for i in 0..=8 {
            path.push(edge(x[1] + (x[0] - x[1]) * i as f32 / 8.0, y[1]));
        }
        path.push(path[0]);
        path
    };

    s.matte.colour = hex(BLACK);
    let frame = panel(&mut s.matte, true, [-0.40, 0.40], [0.525, 0.665], 0.012);
    s.chrome.tube(&frame, 0.009, 6);
    for i in 1..5 {
        let y = 0.525 + 0.028 * i as f32;
        let bar: Vec<Vec3> = (0..=12)
            .map(|i| -0.39 + 0.065 * i as f32)
            .map(|x| Vec3::new(x, y, skin_z(true, x, y) - 0.014))
            .collect();
        s.chrome.tube(&bar, 0.004, 4);
    }
    s.matte.colour = hex(0xb9b4a4);
    panel(&mut s.matte, false, [-0.26, 0.26], [0.53, 0.64], 0.020);
    s.matte.colour = hex(0x1a1a1c);
    for i in 0..7 {
        // Not letters, just the look of a plate from far away.
        if i != 3 {
            let x = -0.205 + 0.06 * i as f32;
            panel(&mut s.matte, false, [x, x + 0.038], [0.557, 0.613], 0.022);
        }
    }

    for side in [-1.0, 1.0] {
        let x = 0.59 * side;
        let z = skin_z(true, 0.52, 0.605) - 0.008;
        let bezel = [Vec3::new(x, 0.605, z + 0.12), Vec3::new(x, 0.605, z)];
        s.chrome.tube(&bezel, 0.098, 28);
        s.lens
            .ellipsoid(Vec3::new(x, 0.605, z), Vec3::new(0.083, 0.083, 0.022));

        let mut lamp = [0.44 * side, 0.70 * side];
        lamp.sort_by(f32::total_cmp);
        let frame = panel(&mut s.tail, false, lamp, [0.585, 0.695], 0.014);
        s.chrome.tube(&frame, 0.007, 6);
        // Two round bulbs behind each glass, and the bar between them.
        for x in [0.505, 0.635] {
            let at = Vec3::new(x * side, 0.64, skin_z(false, x, 0.64) + 0.014);
            s.bulbs.ellipsoid(at, Vec3::new(0.030, 0.030, 0.007));
            s.chrome
                .tube(&circle(at + Vec3::Z * 0.002, 0.041), 0.0035, 5);
        }
    }

    s.bumpers = coupe_bumpers();
    s.chrome.colour = LinearRgba::WHITE;
    for x in [-0.52, -0.44] {
        s.chrome.tube(
            &[Vec3::new(x, 0.285, 1.8), Vec3::new(x, 0.280, 2.15)],
            0.024,
            12,
        );
        s.matte.colour = hex(BLACK);
        s.matte
            .ellipsoid(Vec3::new(x, 0.280, 2.146), Vec3::new(0.019, 0.019, 0.008));
    }
}

fn coupe_bumpers() -> [Shape; 2] {
    let mut bumpers = [Shape::default(), Shape::default()];
    for (end, middle) in BUMPERS.into_iter().enumerate() {
        let front = end == 0;
        // A bar round the end, and a little way along the flanks.
        let path: Vec<Vec3> = (0..=40)
            .map(|i| {
                let a = -1.16 + 2.32 * i as f32 / 40.0;
                let p = if front { a } else { 4.0 - a };
                let at = ring(p, FRONT - 0.045, REAR + 0.045, HALF_WIDTH + 0.028, 6.0);
                Vec3::new(at.x, middle.y, at.y) - middle
            })
            .collect();
        bumpers[end].ribbon(&path, 0.05, 0.022);
    }
    bumpers
}

/// A ring that faces backward.
fn circle(centre: Vec3, radius: f32) -> Vec<Vec3> {
    (0..=24)
        .map(|i| {
            let (sin, cos) = (TAU * i as f32 / 24.0).sin_cos();
            centre + Vec3::new(cos, sin, 0.0) * radius
        })
        .collect()
}

/// A tyre and an eight-spoke rim, about the X axis, face to the right.
fn wheel() -> (Shape, Shape) {
    let (mut tyre, mut rim) = (Shape::default(), Shape::default());
    let r = WHEEL_RADIUS;
    tyre.colour = hex(0x101011);
    tyre.lathe(
        &[
            (-0.085, 0.205),
            (-0.096, 0.235),
            (-0.099, 0.27),
            (-0.092, 0.300),
            (-0.078, r - 0.004),
            (-0.045, r),
            (0.0, r),
            (0.045, r),
            (0.078, r - 0.004),
            (0.092, 0.300),
            (0.099, 0.27),
            (0.096, 0.235),
            (0.085, 0.205),
        ],
        48,
    );
    // The dark behind the spokes.
    tyre.colour = hex(0x060606);
    tyre.lathe(&[(0.030, 0.205), (0.022, 0.10), (0.022, 0.001)], 24);
    rim.colour = LinearRgba::rgb(0.55, 0.55, 0.56);
    rim.lathe(
        &[
            (0.028, 0.192),
            (0.070, 0.196),
            (0.088, 0.203),
            (0.091, 0.211),
            (0.084, 0.216),
        ],
        48,
    );
    rim.lathe(
        &[
            (0.050, 0.062),
            (0.066, 0.056),
            (0.072, 0.040),
            (0.074, 0.001),
        ],
        24,
    );
    for i in 0..8 {
        let turn = Quat::from_rotation_x(TAU * i as f32 / 8.0);
        let path = [(0.056, 0.045), (0.060, 0.09), (0.056, 0.14), (0.052, 0.198)]
            .map(|(x, y)| turn * Vec3::new(x, y, 0.0));
        rim.tube(&path, 0.0165, 6);
    }
    (tyre, rim)
}

// ---------------------------------------------------------------------------------------------

fn hex(c: u32) -> LinearRgba {
    Color::srgb_u8((c >> 16) as u8, (c >> 8) as u8, c as u8).to_linear()
}

/// Collects surfaces into one mesh, so that each material is one draw call.
#[derive(Clone)]
struct Shape {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    colours: Vec<[f32; 4]>,
    indices: Vec<u32>,
    colour: LinearRgba,
}

impl Default for Shape {
    fn default() -> Self {
        Self {
            positions: vec![],
            normals: vec![],
            colours: vec![],
            indices: vec![],
            colour: LinearRgba::WHITE,
        }
    }
}

impl Shape {
    /// The same with fewer triangles: corners within `size` metres that face much the same way
    /// become one. Your own car keeps all of its own.
    fn simpler(&self, size: f32) -> Shape {
        let mut kept: HashMap<[i32; 4], (u32, f32)> = HashMap::new();
        let mut simple = Shape {
            colour: self.colour,
            ..default()
        };
        let mut to = Vec::with_capacity(self.positions.len());
        for ((p, n), c) in self.positions.iter().zip(&self.normals).zip(&self.colours) {
            let cell = p.map(|v| (v / size).round() as i32);
            // Which of six ways it faces, so that edges stay edges.
            let axis = (0..3)
                .max_by(|&a, &b| n[a].abs().total_cmp(&n[b].abs()))
                .unwrap();
            let face = axis as i32 * 2 + i32::from(n[axis] > 0.0);
            let next = simple.positions.len() as u32;
            let (at, count) = kept
                .entry([cell[0], cell[1], cell[2], face])
                .or_insert((next, 0.0));
            let i = *at as usize;
            if *at == next {
                simple.positions.push(*p);
                simple.normals.push(*n);
                simple.colours.push(*c);
            } else {
                // The middle of all that fall together.
                for k in 0..3 {
                    simple.positions[i][k] += (p[k] - simple.positions[i][k]) / (*count + 1.0);
                    simple.normals[i][k] += n[k];
                }
            }
            *count += 1.0;
            to.push(*at);
        }
        for n in &mut simple.normals {
            *n = Vec3::from(*n).normalize_or(Vec3::Y).to_array();
        }
        for &[a, b, c] in self.indices.as_chunks::<3>().0 {
            let [a, b, c] = [a, b, c].map(|i| to[i as usize]);
            if a != b && b != c && a != c {
                simple.indices.extend([a, b, c]);
            }
        }
        simple
    }

    fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            // Kept at hand too, for the dents.
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colours)
        .with_inserted_indices(Indices::U32(self.indices))
    }

    /// A smooth sheet. It faces away from `inside`.
    fn grid(&mut self, rows: usize, cols: usize, inside: Vec3, at: impl Fn(usize, usize) -> Vec3) {
        let points: Vec<Vec3> = (0..rows * cols).map(|i| at(i / cols, i % cols)).collect();
        let p = |r: usize, c: usize| points[r * cols + c];
        // Each corner's normal is the sum of those of the triangles round it, the larger the more.
        let mut normals = vec![Vec3::ZERO; points.len()];
        let mut faces = Vec::new();
        for r in 0..rows - 1 {
            for c in 0..cols - 1 {
                let i = r * cols + c;
                for [a, b, d] in [[i, i + 1, i + cols], [i + 1, i + cols + 1, i + cols]] {
                    let normal = (points[b] - points[a]).cross(points[d] - points[a]);
                    if normal.length() < 1e-9 {
                        continue;
                    }
                    for v in [a, b, d] {
                        normals[v] += normal;
                    }
                    faces.push([a, b, d]);
                }
            }
        }
        // Where a sheet closes on itself or at a point, the corners that meet share a normal.
        for r in 0..rows {
            if p(r, 0).distance(p(r, cols - 1)) < 1e-4 {
                let sum = normals[r * cols] + normals[r * cols + cols - 1];
                (normals[r * cols], normals[r * cols + cols - 1]) = (sum, sum);
            }
        }
        for c in [0, cols - 1] {
            if p(0, c).distance(p(rows - 1, c)) < 1e-4 {
                let sum: Vec3 = (0..rows).map(|r| normals[r * cols + c]).sum();
                (0..rows).for_each(|r| normals[r * cols + c] = sum);
            }
        }
        for r in [0, rows - 1] {
            if (1..cols).all(|c| p(r, 0).distance(p(r, c)) < 1e-4) {
                let sum: Vec3 = (0..cols).map(|c| normals[r * cols + c]).sum();
                (0..cols).for_each(|c| normals[r * cols + c] = sum);
            }
        }
        let outward: f32 = points
            .iter()
            .zip(&normals)
            .map(|(p, n)| (p - inside).dot(*n))
            .sum();
        let sign = outward.signum();
        let base = self.positions.len() as u32;
        for (point, normal) in points.iter().zip(normals) {
            self.vertex(*point, normal.normalize_or(Vec3::Y) * sign);
        }
        for [a, b, d] in faces {
            let [a, b, d] = [a, b, d].map(|v| v as u32 + base);
            self.indices
                .extend(if sign > 0.0 { [a, b, d] } else { [a, d, b] });
        }
    }

    fn vertex(&mut self, at: Vec3, normal: Vec3) {
        self.positions.push(at.to_array());
        self.normals.push(normal.to_array());
        self.colours.push(self.colour.to_f32_array());
    }

    /// A round bar along a path.
    fn tube(&mut self, path: &[Vec3], radius: f32, sides: usize) {
        self.bar(path, sides, |_| Vec2::splat(radius));
    }

    /// A flat bar, standing up: half as tall as `tall`, half as thick as `thick`.
    fn ribbon(&mut self, path: &[Vec3], tall: f32, thick: f32) {
        let last = (path.len() - 1) as f32;
        self.bar(path, 14, |i| {
            // Rounded at both ends.
            let k = round(i as f32 / last * 2.0 - 1.0, 12.0).max(0.05);
            Vec2::new(thick * k, tall * k)
        });
    }

    fn bar(&mut self, path: &[Vec3], sides: usize, size: impl Fn(usize) -> Vec2) {
        let last = path.len() - 1;
        let base = self.positions.len() as u32;
        for (i, at) in path.iter().enumerate() {
            let ahead = (path[(i + 1).min(last)] - path[i.saturating_sub(1)]).normalize_or(Vec3::Z);
            let up = if ahead.y.abs() > 0.9 {
                Vec3::Z
            } else {
                Vec3::Y
            };
            let side = ahead.cross(up).normalize();
            let up = side.cross(ahead);
            let size = size(i);
            for k in 0..sides {
                let (sin, cos) = (TAU * k as f32 / sides as f32).sin_cos();
                let out = side * cos * size.x + up * sin * size.y;
                let normal = side * cos * size.y + up * sin * size.x;
                self.vertex(at + out, normal.normalize());
            }
        }
        let n = sides as u32;
        for i in 0..last as u32 {
            for k in 0..n {
                let (a, b) = (base + i * n + k, base + i * n + (k + 1) % n);
                self.indices.extend([a, a + n, b, b, a + n, b + n]);
            }
        }
    }

    /// Turned about the X axis: `(x, radius)` along the profile.
    fn lathe(&mut self, profile: &[(f32, f32)], sides: usize) {
        // Faces away from the hub, which for a disc on the right side is to the right.
        self.grid(profile.len(), sides + 1, Vec3::ZERO, |r, c| {
            let (sin, cos) = (TAU * c as f32 / sides as f32).sin_cos();
            Vec3::new(profile[r].0, profile[r].1 * cos, profile[r].1 * sin)
        });
    }

    fn ellipsoid(&mut self, centre: Vec3, size: Vec3) {
        self.grid(11, 21, centre, |r, c| {
            let (y, flat) = (PI * r as f32 / 10.0).sin_cos();
            let (sin, cos) = (TAU * (c % 20) as f32 / 20.0).sin_cos();
            centre + Vec3::new(y * cos, flat, y * sin) * size
        });
    }

    fn cuboid(&mut self, centre: Vec3, size: Vec3) {
        for axis in 0..3 {
            for side in [-0.5, 0.5] {
                self.grid(2, 2, centre, |r, c| {
                    let (a, b) = (r as f32 - 0.5, c as f32 - 0.5);
                    let unit = match axis {
                        0 => Vec3::new(side, a, b),
                        1 => Vec3::new(a, side, b),
                        _ => Vec3::new(a, b, side),
                    };
                    centre + unit * size
                });
            }
        }
    }
}
