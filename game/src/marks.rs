//! What sliding tyres leave: dark marks on the asphalt, smoke, and dust off the road.

use crate::{
    camera::MainCamera,
    drive::{Drive, DriveSet},
    world::TheRoad,
};
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use road::Surface;

pub struct MarksPlugin;

impl Plugin for MarksPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Marks>()
            .init_resource::<Puffs>()
            .add_systems(Startup, spawn)
            .add_systems(Update, (mark, puff, rest).after(DriveSet));
    }
}

/// Pieces of tyre mark kept; the oldest go first.
const PIECES: usize = 600;
const PUFFS: usize = 90;

#[derive(Component)]
struct MarkMesh;
#[derive(Component)]
struct PuffMesh;

#[derive(Resource)]
struct Marks {
    positions: Vec<[f32; 3]>,
    colours: Vec<[f32; 4]>,
    next: usize,
    /// Each wheel's last edge while it's sliding: left, right, darkness.
    last: [Option<(Vec3, Vec3, f32)>; 4],
}

impl Default for Marks {
    fn default() -> Self {
        Self {
            positions: vec![[0.0; 3]; PIECES * 4],
            colours: vec![[0.0; 4]; PIECES * 4],
            next: 0,
            last: [None; 4],
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Puff {
    at: Vec3,
    going: Vec3,
    colour: Vec3,
    strength: f32,
    /// 0 to 1; 1 and over is gone.
    age: f32,
    life: f32,
    /// Metres it grows to, from its middle.
    grows: f32,
}

#[derive(Resource)]
struct Puffs {
    all: [Puff; PUFFS],
    next: usize,
    due: [f32; 4],
    seed: u32,
}

impl Default for Puffs {
    fn default() -> Self {
        Self {
            all: [Puff {
                age: 1.0,
                life: 1.0,
                ..default()
            }; PUFFS],
            next: 0,
            due: [0.0; 4],
            seed: 7,
        }
    }
}

fn quads(count: usize) -> Mesh {
    let indices = (0..count as u32)
        .flat_map(|i| [0, 1, 2, 2, 1, 3].map(|k| i * 4 + k))
        .collect();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0f32; 3]; count * 4])
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0f32, 1.0, 0.0]; count * 4])
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_UV_0,
        [[0.0f32, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]].repeat(count),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0.0f32; 4]; count * 4])
    .with_inserted_indices(Indices::U32(indices))
}

fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let bare = (
        NoFrustumCulling,
        NotShadowCaster,
        Visibility::Hidden,
        Transform::default(),
    );
    commands.spawn((
        MarkMesh,
        Mesh3d(meshes.add(quads(PIECES))),
        MeshMaterial3d(materials.add(StandardMaterial {
            perceptual_roughness: 0.75,
            alpha_mode: AlphaMode::Blend,
            depth_bias: 40.0,
            cull_mode: None,
            ..default()
        })),
        bare.clone(),
    ));
    // A soft ball.
    const SIZE: u32 = 32;
    let pixels = (0..SIZE * SIZE)
        .flat_map(|i| {
            let p = Vec2::new((i % SIZE) as f32 + 0.5, (i / SIZE) as f32 + 0.5) / SIZE as f32 * 2.0
                - 1.0;
            let soft = (1.0 - p.length()).clamp(0.0, 1.0);
            [
                255,
                255,
                255,
                (soft * soft * (3.0 - 2.0 * soft) * 255.0) as u8,
            ]
        })
        .collect();
    let ball = images.add(Image::new(
        Extent3d {
            width: SIZE,
            height: SIZE,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    ));
    commands.spawn((
        PuffMesh,
        Mesh3d(meshes.add(quads(PUFFS))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color_texture: Some(ball),
            perceptual_roughness: 1.0,
            reflectance: 0.0,
            alpha_mode: AlphaMode::Blend,
            cull_mode: None,
            ..default()
        })),
        NotShadowReceiver,
        bare,
    ));
}

/// Both are drawn, empty, for the first moments, so that their shaders are ready before the first
/// slide and don't stop the picture in the middle of it. Then they cost nothing until needed.
fn rest(
    mut frames: Local<u32>,
    marks: Res<Marks>,
    puffs: Res<Puffs>,
    mut drawn: Query<(&mut Visibility, Has<MarkMesh>), Or<(With<MarkMesh>, With<PuffMesh>)>>,
) {
    *frames += 1;
    if *frames != 120 {
        return;
    }
    for (mut visible, is_marks) in &mut drawn {
        let used = if is_marks {
            marks.colours.iter().any(|c| c[3] > 0.0)
        } else {
            puffs.all.iter().any(|puff| puff.age < 1.0)
        };
        if !used {
            *visible = Visibility::Hidden;
        }
    }
}

fn mark(
    drive: Res<Drive>,
    road: Res<TheRoad>,
    mut marks: ResMut<Marks>,
    drawn: Single<(&Mesh3d, &mut Visibility), With<MarkMesh>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let (mesh, mut visible) = drawn.into_inner();
    let marks = &mut *marks;
    let mut changed = false;
    let side = drive.car.vel.cross(Vec3::Y).normalize_or(Vec3::X) * 0.09;
    for (i, wheel) in drive.car.wheels.iter().enumerate() {
        let dark = ((wheel.skid - 1.2) * 0.25).clamp(0.0, 0.75);
        let ground = road.0.ground(wheel.contact.x, wheel.contact.z);
        if dark == 0.0 || wheel.load < 200.0 || ground.surface == Surface::Grass {
            marks.last[i] = None;
            continue;
        }
        let at = wheel.contact.with_y(ground.height + 0.012);
        let now = (at - side, at + side, dark);
        let Some(last) = marks.last[i] else {
            marks.last[i] = Some((now.0, now.1, 0.0));
            continue;
        };
        if last.0.distance_squared(now.0) < 0.25 * 0.25 {
            continue;
        }
        marks.last[i] = Some(now);
        // A jump (put back on the road) isn't a mark.
        if last.0.distance_squared(now.0) > 9.0 {
            continue;
        }
        let k = marks.next * 4;
        marks.next = (marks.next + 1) % PIECES;
        for (j, (p, a)) in [
            (last.0, last.2),
            (last.1, last.2),
            (now.0, dark),
            (now.1, dark),
        ]
        .into_iter()
        .enumerate()
        {
            marks.positions[k + j] = p.to_array();
            marks.colours[k + j] = [0.012, 0.011, 0.010, a];
        }
        changed = true;
    }
    if changed {
        *visible = Visibility::Visible;
    }
    if changed && let Some(mut mesh) = meshes.get_mut(&mesh.0) {
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, marks.positions.clone());
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, marks.colours.clone());
    }
}

fn puff(
    drive: Res<Drive>,
    road: Res<TheRoad>,
    time: Res<Time>,
    camera: Single<&Transform, With<MainCamera>>,
    mut puffs: ResMut<Puffs>,
    drawn: Single<(&Mesh3d, &mut Visibility), With<PuffMesh>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut shown: Local<bool>,
    mut without: Local<Option<bool>>,
) {
    let dt = time.delta_secs().min(0.1);
    let (mesh, mut visible) = drawn.into_inner();
    let puffs = &mut *puffs;
    let car = &drive.car;
    for (i, wheel) in car.wheels.iter().enumerate() {
        if wheel.load < 100.0 {
            continue;
        }
        let ground = road.0.ground(wheel.contact.x, wheel.contact.z);
        let surface = ground.surface;
        // Off a wet road the wheels throw up spray.
        let wet = if *without.get_or_insert_with(|| crate::look::leaves_out("nospray")) {
            0.0
        } else {
            road.0.storm(drive.s)
        };
        let deep = wet * (road.0.puddle(ground.s, ground.lateral) * 3.0).min(1.0);
        let (rate, colour, strength, life) = match surface {
            Surface::Asphalt if wet > 0.1 => (
                (car.vel.length() - 6.0) * (0.6 * wet + 1.0 * deep),
                Vec3::new(0.62, 0.66, 0.72),
                0.42 + 0.4 * deep,
                0.5,
            ),
            Surface::Asphalt => (
                (wheel.skid - 3.0) * 5.0,
                Vec3::new(0.75, 0.73, 0.72),
                0.22,
                1.3,
            ),
            Surface::Gravel => (
                (car.vel.length() - 4.0) * 1.2 + wheel.skid * 3.0,
                Vec3::new(0.55, 0.45, 0.34),
                0.30,
                1.6,
            ),
            Surface::Grass => (wheel.skid * 2.5, Vec3::new(0.40, 0.34, 0.24), 0.22, 0.9),
        };
        // Spray stays small: big soft balls right behind the car cover the picture many times over.
        let grows = if surface == Surface::Asphalt && wet > 0.1 {
            0.5 + 0.3 * deep
        } else {
            1.5
        };
        puffs.due[i] += rate.clamp(0.0, 30.0) * dt;
        while puffs.due[i] >= 1.0 {
            puffs.due[i] -= 1.0;
            let mut random = || {
                puffs.seed = puffs
                    .seed
                    .wrapping_mul(1_664_525)
                    .wrapping_add(1_013_904_223);
                (puffs.seed >> 16) as f32 / 65_535.0 - 0.5
            };
            let jitter = Vec3::new(random(), random() * 0.3, random());
            puffs.all[puffs.next] = Puff {
                at: wheel.contact + Vec3::Y * 0.15 + jitter * 0.3,
                going: car.vel * 0.25 + jitter * 1.6 + Vec3::Y * 0.7,
                colour,
                strength,
                age: 0.0,
                life: life * (1.0 + random() * 0.5),
                grows,
            };
            puffs.next = (puffs.next + 1) % PUFFS;
        }
    }

    let (mut positions, mut colours) = (vec![[0.0; 3]; PUFFS * 4], vec![[0.0; 4]; PUFFS * 4]);
    let mut any = false;
    for (i, puff) in puffs.all.iter_mut().enumerate() {
        puff.age += dt / puff.life;
        if puff.age >= 1.0 {
            continue;
        }
        any = true;
        puff.at += puff.going * dt;
        puff.going *= 1.0 - (1.8 * dt).min(1.0);
        let size = 0.25 + puff.grows * puff.age.sqrt();
        let (right, up) = (camera.right() * size, camera.up() * size);
        // It rests on the ground, not in it.
        let at = puff.at + Vec3::Y * size * 0.75;
        // Not in the driver's eyes.
        let clear = ((at.distance(camera.translation) - 2.5) / 4.0).clamp(0.0, 1.0);
        let fade = puff.strength * (1.0 - puff.age).powi(2) * (puff.age * 12.0).min(1.0) * clear;
        // Too faint to see is still drawn, unless it's left out.
        if fade < 0.006 {
            continue;
        }
        for (j, corner) in [-right + up, right + up, -right - up, right - up]
            .into_iter()
            .enumerate()
        {
            positions[i * 4 + j] = (at + corner).to_array();
            colours[i * 4 + j] = [puff.colour.x, puff.colour.y, puff.colour.z, fade];
        }
    }
    // Nothing to see costs nothing.
    if any != *shown {
        *visible = if any {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    if any && let Some(mut mesh) = meshes.get_mut(&mesh.0) {
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
    }
    *shown = any;
}
