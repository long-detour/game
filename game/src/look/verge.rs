//! The wild flowers and weeds between the gravel and the meadow, grown by webgpu-biome and packed by
//! `tools/verge.py`. Each kind has its own patches and its own distance from the road, so that they
//! stand in drifts, a few kinds in any one place.

use super::{
    Lit, Live, NOT_MIRRORED,
    ground::Built,
    lie::Lie,
    photo,
    plants::unit,
    scans::{Scan, models},
};
use crate::{
    beside::asset,
    camera::MainCamera,
    quality::Quality,
    world::{TheRoad, on_the_long_road},
};
use bevy::{
    camera::visibility::RenderLayers, light::NotShadowCaster, mesh::MeshTag,
    platform::collections::HashMap, prelude::*,
};
use road::{
    Road, Surface,
    noise::{hills, smoothstep},
};
use std::f32::consts::TAU;

pub struct VergePlugin;

impl Plugin for VergePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Grown>()
            .add_systems(Startup, load)
            .add_systems(
                Update,
                (
                    anew.run_if(resource_changed::<Quality>),
                    grow.run_if(on_the_long_road),
                )
                    .chain()
                    .after(Built),
            );
    }
}

/// Where a kind grows.
struct Home {
    /// Metres from the road's middle: where it begins, is at its thickest and ends.
    out: [f32; 3],
    /// How large its patches are, metres, and how much of its strip they take, 0 to 1.
    patch: f32,
    share: f32,
    /// Times its real size, from and to.
    size: (f32, f32),
    /// Under trees, or else in the open.
    shade: bool,
}

const fn home(out: [f32; 3], patch: f32, share: f32, size: (f32, f32)) -> Home {
    Home {
        out,
        patch,
        share,
        size,
        shade: false,
    }
}

/// What grows under trees.
const fn woods(out: [f32; 3], patch: f32, share: f32, size: (f32, f32)) -> Home {
    Home {
        shade: true,
        ..home(out, patch, share, size)
    }
}

struct Kind {
    /// As they look nearby, as many light ones, and a very light one for all of them.
    models: Vec<Handle<Mesh>>,
    look: Handle<Lit<Scan>>,
    home: Home,
}

#[derive(Resource)]
struct Kinds(Vec<Kind>);

macro_rules! plants {
    ($($name:literal $home:expr),* $(,)?) => {
        [$((
            asset!(concat!("verge/", $name, ".bin")),
            asset!(concat!("verge/", $name, ".webp")),
            asset!(concat!("verge/", $name, "_n.webp")),
            $home,
        )),*]
    };
}

fn load(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut scans: ResMut<Assets<Lit<Scan>>>,
    live: Res<Live>,
) {
    let all = plants![
        "oxeyeDaisy" home([4.9, 5.8, 10.0], 9.0, 0.50, (0.8, 1.25)),
        "yarrow" home([5.0, 6.2, 11.0], 7.0, 0.38, (0.8, 1.3)),
        "broadDock" home([5.0, 5.8, 8.0], 5.0, 0.20, (0.6, 1.0)),
        "meadowsweet" home([5.8, 7.2, 9.5], 12.0, 0.30, (0.8, 1.15)),
        "cowParsley" home([5.6, 8.0, 15.0], 16.0, 0.42, (0.8, 1.2)),
        "lupin" home([5.6, 8.5, 18.0], 20.0, 0.46, (0.8, 1.25)),
        "goldenrod" home([6.5, 9.5, 18.0], 13.0, 0.34, (0.8, 1.2)),
        "spearThistle" home([6.5, 9.0, 18.0], 6.0, 0.16, (0.7, 1.2)),
        "stingingNettle" home([7.5, 11.0, 14.0], 11.0, 0.32, (0.8, 1.3)),
        "bilberry" woods([8.0, 20.0, 46.0], 9.0, 0.50, (1.3, 2.0)),
        "bracken" woods([8.5, 17.0, 40.0], 14.0, 0.62, (1.1, 1.6)),
        "ladyFern" woods([7.0, 14.0, 34.0], 8.0, 0.56, (1.2, 1.8)),
        "foxglove" woods([7.5, 11.0, 20.0], 8.0, 0.36, (1.0, 1.4)),
        "heather" woods([8.0, 14.0, 30.0], 8.0, 0.30, (0.9, 1.5)),
        "fireweed" home([7.5, 13.0, 24.0], 22.0, 0.48, (0.85, 1.3)),
    ];
    let kinds = all.map(|(bin, webp, bumps, home)| Kind {
        models: models(bin).into_iter().map(|m| meshes.add(m)).collect(),
        look: scans.add(live.lit(Scan {
            photo: images.add(photo::leafy(webp, 0.45)),
            bumps: images.add(photo::layers(&[bumps], false, false)),
            form: Vec4::new(0.55, 0.22, REACH, 0.95),
        })),
        home,
    });
    commands.insert_resource(Kinds(kinds.into()));
}

/// Metres of road whose plants are laid out together.
const STRETCH: f32 = 8.0;
/// Only where the trip begins, for now, as with the scans.
const UNTIL: f32 = 800.0;
/// How far off they're there, and up to where they have all their leaves.
const REACH: f32 = 85.0;
const WHOLE: f32 = 15.0;
/// From there on a few leaves do.
const FEW: f32 = 36.0;
/// Places tried on each side of a stretch, in the normal setting, and how far out they go.
const PLACES: f32 = 75.0;
const WIDE: (f32, f32) = (4.9, 24.0);
/// The same for what grows under trees.
const SHADY_PLACES: f32 = 60.0;
const SHADY: (f32, f32) = (7.0, 44.0);

struct Plant {
    entity: Entity,
    at: Vec3,
    kind: usize,
    model: usize,
    /// 0 with all its leaves, 1 light, 2 with a few.
    level: usize,
}

#[derive(Resource, Default)]
struct Grown(HashMap<i32, Vec<Plant>>);

/// Another setting has more of them or fewer.
fn anew(mut commands: Commands, mut grown: ResMut<Grown>) {
    for plant in grown.0.drain().flat_map(|(_, plants)| plants) {
        commands.entity(plant.entity).despawn();
    }
}

fn grow(
    mut commands: Commands,
    camera: Single<&Transform, With<MainCamera>>,
    (kinds, quality): (Res<Kinds>, Res<Quality>),
    road: Res<TheRoad>,
    mut lie: ResMut<Lie>,
    mut grown: ResMut<Grown>,
) {
    let eye = camera.translation;
    let s = road.0.nearest(eye.x, eye.z).0;
    let near = |stretch: i32| {
        let middle = (stretch as f32 + 0.5) * STRETCH;
        (middle - s).abs() < REACH + STRETCH
    };
    grown.0.retain(|&stretch, plants| {
        let stays = near(stretch);
        if !stays {
            plants
                .iter()
                .for_each(|p| commands.entity(p.entity).despawn());
        }
        stays
    });
    let has = quality.has();
    for plant in grown.0.values_mut().flatten() {
        let level = level(plant.at.distance(eye), plant.level, has.branches);
        if level != plant.level {
            plant.level = level;
            let mesh = kinds.0[plant.kind].model(plant.model, level);
            commands.entity(plant.entity).insert(Mesh3d(mesh));
        }
    }
    let first = grown.0.is_empty();
    let here = (s / STRETCH).floor() as i32;
    let far = (REACH / STRETCH) as i32 + 1;
    for stretch in (here - far).max(0)..=(here + far).min((UNTIL / STRETCH) as i32) {
        if !near(stretch) || grown.0.contains_key(&stretch) {
            continue;
        }
        let bed = Bed {
            road: &road.0,
            kinds: &kinds.0,
            stretch,
        };
        let plants = bed.plant(PLACES * has.grass.sqrt(), &mut lie, &mut commands);
        grown.0.insert(stretch, plants);
        // All at once before the first picture, then one a frame.
        if !first {
            return;
        }
    }
}

/// How many leaves a plant has so far away. A little further for losing some than for getting them
/// back, or one might do both by turns.
fn level(away: f32, now: usize, branches: f32) -> usize {
    let from = [WHOLE * branches.min(1.15), FEW * branches.clamp(0.7, 1.33)];
    let beyond = |(i, &from): (usize, &f32)| away > from + if now > i { 0.0 } else { 1.5 };
    from.iter().enumerate().filter(|&step| beyond(step)).count()
}

impl Kind {
    fn model(&self, which: usize, level: usize) -> Handle<Mesh> {
        let different = self.models.len() / 2;
        let i = if level == 2 {
            2 * different
        } else {
            which + level * different
        };
        self.models[i].clone()
    }
}

impl Home {
    /// How well kind `k` does at a place, above 0 where it grows.
    fn suits(&self, k: usize, p: Vec3, out: f32) -> f32 {
        let [from, best, to] = self.out;
        let strip = smoothstep(from, best, out) * (1.0 - smoothstep(best, to, out));
        // -1 to 1, most of it near 0.
        let patch = hills(p.x, p.z, self.patch, 2, 90 + k as u32);
        strip.sqrt() * 0.5 + patch - 0.5 + (self.share - 0.5) * 0.7
    }
}

/// From this number on a plant is one for the shade.
const SECOND: u32 = 100_000;

struct Bed<'a> {
    road: &'a Road,
    kinds: &'a [Kind],
    stretch: i32,
}

impl Bed<'_> {
    fn plant(&self, places: f32, lie: &mut Lie, commands: &mut Commands) -> Vec<Plant> {
        let open = (places * 2.0) as u32;
        let shady = (places * 2.0 * SHADY_PLACES / PLACES) as u32;
        // The second lot has numbers of its own, so that more of the first change none of it.
        (0..open)
            .chain(SECOND..SECOND + shady)
            .filter_map(|i| self.one(i, lie, commands))
            .collect()
    }

    fn one(&self, i: u32, lie: &mut Lie, commands: &mut Commands) -> Option<Plant> {
        let dice = |k| unit(self.stretch as u32 ^ 0x3a7d, i * 8 + k);
        let side = if i.is_multiple_of(2) { -1.0 } else { 1.0 };
        let shade = i >= SECOND;
        let (from, to) = if shade { SHADY } else { WIDE };
        let out = from + (to - from) * dice(0).powf(1.5);
        let s = (self.stretch as f32 + dice(1)) * STRETCH;
        let p = self.road.beside(s, side * out);
        let suits = self.kinds.iter().enumerate();
        let suits = suits.filter(|(_, kind)| kind.home.shade == shade);
        let suits = suits.map(|(k, kind)| (k, kind.home.suits(k, p, out)));
        let (k, well) = suits.max_by(|a, b| a.1.total_cmp(&b.1))?;
        // Thick in the middle of a patch, single ones at its edge, and some on their own.
        if dice(2) > smoothstep(-0.10, 0.30, well) + 0.02 {
            return None;
        }
        let ground = self.road.ground(p.x, p.z);
        // Some of each stand among the others where the woods begin.
        let here = lie.wooded(p.x, p.z) > if shade { 0.35 } else { 0.55 };
        if self.road.mown(s) || ground.surface != Surface::Grass || here != shade || self.taken(p) {
            return None;
        }
        let kind = &self.kinds[k];
        let (small, large) = kind.home.size;
        // The best ones stand where the patch is thickest.
        let size = small + (large - small) * (0.6 * dice(3) + 0.4 * smoothstep(0.0, 0.4, well));
        let lean = Quat::from_rotation_arc(
            Vec3::Y,
            Vec3::new(dice(5) - 0.5, 4.0, dice(6) - 0.5).normalize(),
        );
        let place = Transform::from_translation(p - Vec3::Y * 0.02)
            .with_rotation(lean * Quat::from_rotation_y(dice(4) * TAU))
            .with_scale(Vec3::splat(size));
        let model = (dice(7) * (kind.models.len() / 2) as f32) as usize;
        let sun = lie.sun(self.road, p.x, p.z);
        let woods = lie.woods(p.x, p.y + 0.4, p.z, 2.0);
        let tint = 0.85 + 0.3 * dice(3);
        let tag = [sun * 255.0, tint * 100.0, woods * 255.0, 255.0].map(|n| n as u8);
        let plant = commands.spawn((
            Mesh3d(kind.model(model, 2)),
            MeshMaterial3d(kind.look.clone()),
            MeshTag::new(u32::from_le_bytes(tag)),
            RenderLayers::layer(NOT_MIRRORED),
            NotShadowCaster,
            place,
        ));
        Some(Plant {
            entity: plant.id(),
            at: p,
            kind: k,
            model,
            level: 2,
        })
    }

    /// Whether a wall, a fence or a tree stands there.
    fn taken(&self, p: Vec3) -> bool {
        let mut solids = vec![];
        self.road.solids_near(p.x, p.z, 1.0, &mut solids);
        solids.iter().any(|solid| solid.distance(p.xz()) < 0.25)
    }
}
