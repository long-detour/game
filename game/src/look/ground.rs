//! The road, the land and the water, built in slabs as the car comes near, all with one material.
//!
//! Along the road runs a fine strip that follows it exactly. Around it lies a square grid, coarser
//! further out, that dips under the strip. The sun never moves, so what it doesn't reach beyond
//! the shadow map (behind hills, in the woods) is worked out here once.

use super::{
    photo,
    sky::SkyPhoto,
    sun_direction,
    weather::{Lit, Live},
};
use crate::{camera::MainCamera, world::TheRoad};
use bevy::platform::collections::{HashMap, HashSet};
use bevy::{
    asset::{RenderAssetUsages, embedded_asset},
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};
use road::{Kind, Road};

/// A slab is this deep, along -Z.
pub const SLAB: f32 = 96.0;
const TILE: f32 = 16.0;
/// The land goes this far to each side.
const WIDE: f32 = 1200.0;
const AHEAD: f32 = 1500.0;
const BEHIND: f32 = 300.0;

pub struct GroundPlugin;

impl Plugin for GroundPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "ground.wesl");
        embedded_asset!(app, "water.wesl");
        app.add_plugins((
            MaterialPlugin::<Lit<GroundMaterial>>::default(),
            MaterialPlugin::<Lit<WaterMaterial>>::default(),
        ))
        .init_resource::<Lie>()
        .init_resource::<Slabs>()
        .add_systems(Startup, load)
        .add_systems(Update, build.in_set(Built));
    }
}

/// After this, `Lie` knows this frame's new slabs.
#[derive(SystemSet, Clone, PartialEq, Eq, Hash, Debug)]
pub struct Built;

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct GroundMaterial {
    #[texture(0, dimension = "2d_array")]
    #[sampler(1)]
    colours: Handle<Image>,
    #[texture(2, dimension = "2d_array")]
    #[sampler(3)]
    bumps: Handle<Image>,
}

impl Material for GroundMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://long_road/look/ground.wesl".into()
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct WaterMaterial {
    #[texture(0)]
    #[sampler(1)]
    photo: Handle<Image>,
}

impl Material for WaterMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://long_road/look/water.wesl".into()
    }
    fn enable_shadows() -> bool {
        false
    }
}

#[derive(Resource)]
pub struct Skins {
    pub ground: Handle<Lit<GroundMaterial>>,
    water: Handle<Lit<WaterMaterial>>,
}

macro_rules! ground_photos {
    ($end:literal: $($name:literal)*) => {
        [$(include_bytes!(concat!("../../assets/ground/", $name, $end)).as_slice()),*]
    };
}

pub fn load(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut grounds: ResMut<Assets<Lit<GroundMaterial>>>,
    mut waters: ResMut<Assets<Lit<WaterMaterial>>>,
    sky: Res<SkyPhoto>,
    live: Res<Live>,
) {
    let colours =
        ground_photos!(".webp": "asphalt" "asphalt_worn" "grass" "gravel" "rock" "litter");
    let bumps =
        ground_photos!("_n.webp": "asphalt" "asphalt_worn" "grass" "gravel" "rock" "litter");
    commands.insert_resource(Skins {
        ground: grounds.add(live.lit(GroundMaterial {
            colours: images.add(photo::layers(&colours, true)),
            bumps: images.add(photo::layers(&bumps, false)),
        })),
        water: waters.add(live.lit(WaterMaterial {
            photo: sky.0.clone(),
        })),
    });
}

/// How the land lies: heights, sun and trees on coarse grids, kept once worked out.
#[derive(Resource, Default)]
pub struct Lie {
    heights: HashMap<(i32, i32), f32>,
    suns: HashMap<(i32, i32), f32>,
    /// Squares of `CROWN` metres: the lowest and highest leaves.
    crowns: HashMap<(i32, i32), (f32, f32)>,
    /// Which miles' trees are in `crowns`.
    planted: HashSet<i64>,
}

const COARSE: f32 = 16.0;
const CROWN: f32 = 4.0;

fn mix4(x: f32, z: f32, size: f32, mut at: impl FnMut(i32, i32) -> f32) -> f32 {
    let (x, z) = (x / size, z / size);
    let (i, j) = (x.floor(), z.floor());
    let (u, v) = (x - i, z - j);
    let (i, j) = (i as i32, j as i32);
    let near = at(i, j) * (1.0 - u) + at(i + 1, j) * u;
    let far = at(i, j + 1) * (1.0 - u) + at(i + 1, j + 1) * u;
    near * (1.0 - v) + far * v
}

impl Lie {
    fn height(&mut self, road: &Road, x: f32, z: f32) -> f32 {
        let heights = &mut self.heights;
        mix4(x, z, COARSE, |i, j| {
            *heights
                .entry((i, j))
                .or_insert_with(|| road.height(i as f32 * COARSE, j as f32 * COARSE))
        })
    }

    /// How much sun comes over the hills, 0 to 1.
    pub fn sun(&mut self, road: &Road, x: f32, z: f32) -> f32 {
        let sun = sun_direction();
        let flat = sun.xz().length();
        mix4(x, z, COARSE, |i, j| {
            if let Some(&known) = self.suns.get(&(i, j)) {
                return known;
            }
            let from = Vec2::new(i as f32, j as f32) * COARSE;
            let y = self.height(road, from.x, from.y) + 1.0;
            let mut clear: f32 = 1.0;
            let mut d = 14.0;
            while d < 650.0 {
                let p = from + sun.xz() / flat * d;
                let over = y + sun.y / flat * d - self.height(road, p.x, p.y);
                clear = clear.min(over / (d * 0.02) + 0.5);
                if clear <= 0.0 {
                    break;
                }
                d *= 1.16;
            }
            let clear = clear.clamp(0.0, 1.0);
            self.suns.insert((i, j), clear);
            clear
        })
    }

    /// How much sun comes past the trees to `y` metres high, 0 to 1.
    pub fn woods(&self, x: f32, y: f32, z: f32, from: f32) -> f32 {
        let sun = sun_direction();
        let flat = sun.xz().length();
        let mut clear = 1.0;
        let mut d = from;
        while d < 120.0 {
            let p = Vec2::new(x, z) + sun.xz() / flat * d;
            let at = y + sun.y / flat * d;
            let cell = ((p.x / CROWN).floor() as i32, (p.y / CROWN).floor() as i32);
            if let Some(&(low, high)) = self.crowns.get(&cell)
                && at > low
                && at < high
            {
                clear *= 0.62;
            }
            d += CROWN;
        }
        clear
    }

    /// How thick the trees stand here, 0 to 1.
    fn wooded(&self, x: f32, z: f32) -> f32 {
        let (i, j) = ((x / CROWN).floor() as i32, (z / CROWN).floor() as i32);
        let mut n = 0.0;
        for a in -2..=2 {
            for b in -2..=2 {
                if self.crowns.contains_key(&(i + a, j + b)) {
                    n += 1.0;
                }
            }
        }
        (n / 14.0f32).min(1.0)
    }

    fn plant(&mut self, road: &Road, index: i64) {
        if !self.planted.insert(index) {
            return;
        }
        let mile = road.placed(index);
        for prop in mile.props() {
            let (tall, wide, bare) = match prop.kind {
                Kind::Pine => (17.0, 3.0, 0.30),
                Kind::Broadleaf => (11.0, 5.0, 0.22),
                _ => continue,
            };
            let p = prop.pos + mile.origin;
            let (tall, wide) = (tall * prop.scale, wide * prop.scale);
            let (from, to) = ((p.xz() - wide * 0.8) / CROWN, (p.xz() + wide * 0.8) / CROWN);
            for i in from.x.floor() as i32..=to.x.floor() as i32 {
                for j in from.y.floor() as i32..=to.y.floor() as i32 {
                    let (low, high) = (p.y + tall * bare, p.y + tall * 0.95);
                    let crown = self.crowns.entry((i, j)).or_insert((low, high));
                    *crown = (crown.0.min(low), crown.1.max(high));
                }
            }
        }
    }

    fn forget(&mut self, past_z: f32) {
        self.heights
            .retain(|&(_, j), _| j as f32 * COARSE <= past_z);
        self.suns.retain(|&(_, j), _| j as f32 * COARSE <= past_z);
        self.crowns.retain(|&(_, j), _| j as f32 * CROWN <= past_z);
    }
}

#[derive(Resource, Default)]
pub struct Slabs {
    pub built: HashMap<i32, Vec<Entity>>,
    work: Option<Work>,
}

/// The slabs that should be there, the nearest first.
pub fn wanted(z: f32) -> impl Iterator<Item = i32> {
    let here = (-z / SLAB).floor() as i32;
    let (ahead, behind) = ((AHEAD / SLAB) as i32, (BEHIND / SLAB) as i32);
    (0..=ahead)
        .flat_map(move |d| [here + d, here - d])
        .filter(move |&i| i >= here - behind && i <= here + ahead)
}

fn build(
    mut commands: Commands,
    camera: Single<&Transform, With<MainCamera>>,
    road: Res<TheRoad>,
    skins: Res<Skins>,
    mut lie: ResMut<Lie>,
    mut slabs: ResMut<Slabs>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let z = camera.translation.z;
    let first = slabs.built.is_empty();
    loop {
        let mut work = match slabs.work.take() {
            Some(work) => work,
            None => match wanted(z).find(|index| !slabs.built.contains_key(index)) {
                Some(index) => Work::new(index),
                None => break,
            },
        };
        work.step(&mut commands, &road.0, &skins, &mut lie, &mut meshes);
        if work.next == COLUMNS + 1 {
            slabs.built.insert(work.index, work.entities);
        } else {
            slabs.work = Some(work);
        }
        // All at once before the first picture; after that a piece a frame, so nothing stutters.
        if !first {
            break;
        }
    }
    let last = (-(z + BEHIND + SLAB * 2.0) / SLAB).floor() as i32;
    if slabs.built.keys().any(|&i| i < last) {
        slabs.built.retain(|&i, entities| {
            if i < last {
                entities.iter().for_each(|&e| commands.entity(e).despawn());
            }
            i >= last
        });
        lie.forget(-(last as f32 - 10.0) * SLAB);
    }
}

#[derive(Default)]
struct Sheet {
    positions: Vec<Vec3>,
    normals: Vec<Vec3>,
    uvs: Vec<Vec2>,
    colours: Vec<Vec4>,
    indices: Vec<u32>,
}

impl Sheet {
    fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colours)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}

/// Metres to the side where the strip has its points.
const ACROSS: [f32; 27] = [
    -16.5, -15.0, -12.0, -9.5, -7.5, -6.0, -5.0, -4.2, -3.75, -2.8, -1.85, -0.9, -0.3, 0.0, 0.3,
    0.9, 1.85, 2.8, 3.75, 4.2, 5.0, 6.0, 7.5, 9.5, 12.0, 15.0, 16.5,
];
/// Metres along between the strip's points.
const ALONG: f32 = 2.0;
/// The grid dips under the strip up to here.
const UNDER: f32 = 14.0;

/// The grid is worked out in this many columns, and drawn in `COLUMNS / JOINED` meshes.
const COLUMNS: usize = 16;
const JOINED: usize = 4;

/// A slab on its way: first the strip, then column after column of the grid.
struct Work {
    index: i32,
    next: usize,
    grid: Sheet,
    entities: Vec<Entity>,
}

impl Work {
    fn new(index: i32) -> Self {
        Self {
            index,
            next: 0,
            grid: default(),
            entities: vec![],
        }
    }

    fn step(
        &mut self,
        commands: &mut Commands,
        road: &Road,
        skins: &Skins,
        lie: &mut Lie,
        meshes: &mut Assets<Mesh>,
    ) {
        let step = self.next;
        self.next += 1;
        slab(self, step, commands, road, skins, lie, meshes);
    }
}

fn slab(
    work: &mut Work,
    step: usize,
    commands: &mut Commands,
    road: &Road,
    skins: &Skins,
    lie: &mut Lie,
    meshes: &mut Assets<Mesh>,
) {
    let index = work.index;
    let (z0, z1) = (-index as f32 * SLAB, -(index + 1) as f32 * SLAB);
    for z in [z0 + 30.0, z1, z1 - 130.0] {
        lie.plant(road, road.index_of(z));
    }
    let water = road.placed(road.index_of((z0 + z1) * 0.5)).water();
    let over_water = |y: f32| water.map_or(1.0, |w| ((y - w) * 0.1).clamp(0.0, 1.0));
    let mut spawn = |sheet: Sheet, x: f32| {
        // Around its own middle, so positions stay exact far down the road.
        let at = Vec3::new(x, 0.0, z0);
        let mut sheet = sheet;
        sheet.positions.iter_mut().for_each(|p| *p -= at);
        commands
            .spawn((
                Mesh3d(meshes.add(sheet.mesh())),
                MeshMaterial3d(skins.ground.clone()),
                Transform::from_translation(at),
                NotShadowCaster,
            ))
            .id()
    };
    if step == 0 {
        // The strip: the stretch of road whose middle lies in this slab.
        let (from, to) = (reaches(road, z0), reaches(road, z1));
        let rows = ((to - from) / ALONG).ceil().max(1.0) as usize;
        let mut strip = Sheet::default();
        let columns = ACROSS.len();
        for row in 0..=rows {
            let s = from + (to - from) * row as f32 / rows as f32;
            let frame = road.at(s);
            let right = Vec3::new(frame.right.x, 0.0, frame.right.z).normalize();
            for lateral in ACROSS {
                let mut p = frame.pos + right * lateral;
                let ground = road.ground(p.x, p.z);
                p.y = ground.height;
                // A lay-by: gravel where the shader would expect grass.
                let side = lateral.abs();
                let stony = if side > 5.5 {
                    ground.surface == road::Surface::Gravel
                } else {
                    let out = frame.pos + right * lateral * 1.3;
                    side > 4.9 && road.ground(out.x, out.z).surface == road::Surface::Gravel
                };
                let sun = lie.sun(road, p.x, p.z);
                strip.colours.push(Vec4::new(
                    sun,
                    lie.woods(p.x, p.y + 0.2, p.z, 2.0),
                    if stony {
                        -1.0
                    } else if side < 4.0 {
                        // No trees on the asphalt: there it says how deep water stands in the wet.
                        road.puddle(s, lateral).min(0.5) * 2.0
                    } else {
                        lie.wooded(p.x, p.z) * ((lateral.abs() - 5.0) / 6.0).clamp(0.0, 1.0)
                    },
                    over_water(p.y),
                ));
                if lateral.abs() > 16.0 {
                    p.y -= 0.7;
                }
                strip.positions.push(p);
                strip.uvs.push(Vec2::new(lateral, s));
            }
        }
        for row in 0..=rows {
            for column in 0..columns {
                let at = |r: usize, c: usize| strip.positions[r * columns + c];
                let side = at(row, (column + 1).min(columns - 2).max(1))
                    - at(row, column.saturating_sub(1).max(1).min(columns - 3));
                let along = at((row + 1).min(rows), column) - at(row.saturating_sub(1), column);
                strip.normals.push(side.cross(along).normalize_or(Vec3::Y));
                if row < rows && column + 1 < columns {
                    let a = (row * columns + column) as u32;
                    let b = a + columns as u32;
                    strip.indices.extend([a, a + 1, b, b, a + 1, b + 1]);
                }
            }
        }
        work.entities.push(spawn(strip, 0.0));
        return;
    }
    let column = (step - 1) as i32;

    let tiles = (WIDE / TILE) as i32;
    let wide = tiles * 2 / COLUMNS as i32;
    let columns = -tiles + column * wide..if step == COLUMNS {
        tiles
    } else {
        -tiles + (column + 1) * wide
    };
    let mut lateral_of: HashMap<(i32, i32), f32> = HashMap::new();
    let mut fineness = |i: i32, j: i32| {
        let side = *lateral_of.entry((i, j)).or_insert_with(|| {
            let (x, z) = ((i as f32 + 0.5) * TILE, (j as f32 + 0.5) * TILE);
            road.nearest(x, z).1.abs()
        });
        if side < 75.0 {
            4
        } else if side < 230.0 {
            2
        } else {
            1
        }
    };
    for j in (z1 / TILE).round() as i32..(z0 / TILE).round() as i32 {
        for i in columns.clone() {
            let n = fineness(i, j);
            let step = TILE / n as f32;
            let beside = [
                fineness(i - 1, j),
                fineness(i + 1, j),
                fineness(i, j - 1),
                fineness(i, j + 1),
            ];
            let sheet = &mut work.grid;
            let first = sheet.positions.len() as u32;
            let (x0, z0) = (i as f32 * TILE, j as f32 * TILE);
            let height = |x: f32, z: f32| {
                let y = road.height(x, z);
                if n < 4 {
                    return y;
                }
                let side = road.nearest(x, z).1.abs();
                y - 1.2 * ((UNDER - side) / 4.0).clamp(0.0, 1.0)
            };
            for b in 0..=n {
                for a in 0..=n {
                    let (x, z) = (x0 + a as f32 * step, z0 + b as f32 * step);
                    // Along a coarser neighbour, lie on its straight edge.
                    let edge = if a == 0 && beside[0] < n {
                        Some((beside[0], false))
                    } else if a == n && beside[1] < n {
                        Some((beside[1], false))
                    } else if b == 0 && beside[2] < n {
                        Some((beside[2], true))
                    } else if b == n && beside[3] < n {
                        Some((beside[3], true))
                    } else {
                        None
                    };
                    let y = if let Some((m, along_x)) = edge {
                        let wide = TILE / m as f32;
                        let (start, at) = if along_x { (x0, x) } else { (z0, z) };
                        let low = start + ((at - start) / wide).floor() * wide;
                        let t = (at - low) / wide;
                        let y = |v: f32| {
                            if along_x { height(v, z) } else { height(x, v) }
                        };
                        if t == 0.0 {
                            y(low)
                        } else {
                            y(low) * (1.0 - t) + y(low + wide) * t
                        }
                    } else {
                        height(x, z)
                    };
                    let d = step * 0.5;
                    let slope = |x: f32, z: f32| {
                        if n == 4 {
                            road.height(x, z)
                        } else {
                            lie.height(road, x, z)
                        }
                    };
                    let mut slope = slope;
                    let d = if n == 4 { d } else { COARSE * 0.6 };
                    let normal = Vec3::new(
                        slope(x - d, z) - slope(x + d, z),
                        2.0 * d,
                        slope(x, z - d) - slope(x, z + d),
                    )
                    .normalize();
                    sheet.positions.push(Vec3::new(x, y, z));
                    sheet.normals.push(normal);
                    let side = if n == 4 { road.nearest(x, z).1 } else { 99.0 };
                    sheet
                        .uvs
                        .push(Vec2::new(if side.abs() < 9.0 { 9.0 } else { 99.0 }, 0.0));
                    let sun = lie.sun(road, x, z);
                    sheet.colours.push(Vec4::new(
                        sun,
                        lie.woods(x, y + 0.2, z, 2.0),
                        lie.wooded(x, z),
                        over_water(y),
                    ));
                    if a < n && b < n {
                        let q = first + (b * (n + 1) + a) as u32;
                        let r = q + n as u32 + 1;
                        sheet.indices.extend([q, r, q + 1, q + 1, r, r + 1]);
                    }
                }
            }
        }
    }
    if step.is_multiple_of(JOINED) {
        let grid = std::mem::take(&mut work.grid);
        work.entities
            .push(spawn(grid, ((step / JOINED) as f32 - 2.5) * WIDE * 0.5));
    }

    if step == COLUMNS
        && let Some(water) = water
    {
        let mesh = Plane3d::default()
            .mesh()
            .size(WIDE * 2.0, SLAB)
            .build()
            .with_removed_attribute(Mesh::ATTRIBUTE_UV_0);
        work.entities.push(
            commands
                .spawn((
                    Mesh3d(meshes.add(mesh)),
                    MeshMaterial3d(skins.water.clone()),
                    Transform::from_xyz(0.0, water, (z0 + z1) * 0.5),
                    NotShadowCaster,
                ))
                .id(),
        );
    }
}

/// How far along the road first gets to this `z`.
pub fn reaches(road: &Road, z: f32) -> f32 {
    let index = road.index_of(z);
    let (mut low, mut high) = (index as f32 * road::MILE, (index + 1) as f32 * road::MILE);
    for _ in 0..24 {
        let mid = (low + high) * 0.5;
        if road.at(mid).pos.z > z {
            low = mid;
        } else {
            high = mid;
        }
    }
    (low + high) * 0.5
}
