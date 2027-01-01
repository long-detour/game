//! What people have put along the road: guard rails, poles with wires, fences and walls. `crates/road`
//! says where. Their surfaces are photographs from Poly Haven, made by `tools/made.py`.

mod rows;
mod shapes;

use self::rows::Three;
use super::{
    Lit, Live,
    ground::Built,
    lie::Lie,
    photo,
    scans::{Scan, models},
};
use crate::{beside::asset, drive::Drive, world::TheRoad};
use bevy::{mesh::MeshTag, platform::collections::HashMap, prelude::*};
use road::{Along, Row};

pub struct MadePlugin;

impl Plugin for MadePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load)
            .add_systems(Update, put_up.after(Built));
    }
}

#[derive(Clone, Copy)]
enum Stuff {
    Wood,
    Stone,
    Steel,
}

/// A material for each `Stuff`.
#[derive(Resource)]
struct Surfaces([Handle<Lit<Scan>>; 3]);

/// What's scanned as a whole.
#[derive(Resource)]
struct Whole([(Along, Handle<Mesh>, Handle<Lit<Scan>>); 2]);

fn load(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut scans: ResMut<Assets<Lit<Scan>>>,
    live: Res<Live>,
) {
    let mut surface = |colour, bumps| {
        scans.add(live.lit(Scan {
            photo: images.add(photo::layers(&[colour], true, false)),
            bumps: images.add(photo::layers(&[bumps], false, false)),
            // No leaf, doesn't sway, and never too far off: whole stretches come and go.
            form: Vec4::new(0.0, 0.0, 1.0e6, 0.0),
        }))
    };
    let barrel = surface(
        asset!("scans/barrel_03.webp"),
        asset!("scans/barrel_03_n.webp"),
    );
    let tyre = surface(
        asset!("scans/old_tyre.webp"),
        asset!("scans/old_tyre_n.webp"),
    );
    let mut model = |bin| meshes.add(models(bin).remove(0));
    commands.insert_resource(Whole([
        (Along::Barrel, model(asset!("scans/barrel_03.bin")), barrel),
        (Along::Tyre, model(asset!("scans/old_tyre.bin")), tyre),
    ]));
    let all = [
        (asset!("made/wood.webp"), asset!("made/wood_n.webp")),
        (asset!("made/stone.webp"), asset!("made/stone_n.webp")),
        (asset!("made/steel.webp"), asset!("made/steel_n.webp")),
    ];
    commands.insert_resource(Surfaces(all.map(|(colour, bumps)| surface(colour, bumps))));
}

/// Metres of road whose things are put up together.
const STRETCH: f32 = 48.0;
/// So far behind you and ahead of you they stand.
const BEHIND: f32 = 120.0;
const AHEAD: f32 = 480.0;

/// A mile's rows, and its rails with the side they're on.
struct Plan {
    origin: Vec3,
    rows: Vec<Row>,
    rails: Vec<(f32, Vec<Vec3>)>,
}

impl Plan {
    fn new(mile: &road::Placed) -> Self {
        let rails = mile.rail_lines().into_iter().map(|line| {
            let middle = mile.origin + line[line.len() / 2];
            (mile.lateral(middle.x, middle.z).signum(), line)
        });
        Self {
            origin: mile.origin,
            rows: mile.rows(),
            rails: rails.collect(),
        }
    }

    /// What stands alone in a stretch, in the world.
    fn alone(&self, stretch: i32) -> impl Iterator<Item = (Vec3, Along)> {
        let here = move |row: &&Row| (row.from / STRETCH) as i32 == stretch;
        let single = self.rows.iter().filter(|row| row.points.len() == 1);
        let at = |row: &Row| (row.points[0] + self.origin, row.along);
        single.filter(here).map(at)
    }

    /// Everything that begins within `stretch`, from a point near it, or nothing.
    fn build(&self, road: &road::Road, start: f32, stretch: i32) -> Option<(Vec3, Three)> {
        let (from, to) = (stretch as f32 * STRETCH, (stretch + 1) as f32 * STRETCH);
        let within = |s: f32| s >= from && s < to;
        let middle = road.at(start + (from + to) * 0.5).pos;
        // Lower than all of it: how near the ground something is tells how much sky it sees.
        let foot = middle - Vec3::Y * 1.0;
        let local = |points: &[Vec3]| -> Vec<Vec3> {
            points.iter().map(|&p| p + self.origin - foot).collect()
        };
        let mut parts = Three::default();
        for row in &self.rows {
            let s = |i: usize| row.from + i as f32 * row.along.step();
            let mut points = None;
            for i in (0..row.points.len()).filter(|&i| within(s(i))) {
                let points = points.get_or_insert_with(|| local(&row.points));
                match row.along {
                    Along::Poles => rows::pole(&mut parts, points, i),
                    Along::Fence => rows::fence(&mut parts, points, i),
                    Along::Wall => rows::wall(&mut parts, points, i),
                    Along::Table => rows::table(&mut parts, points[i]),
                    Along::Shed => rows::shed(&mut parts, points[i]),
                    // They're models: `Whole`.
                    Along::Barrel | Along::Tyre => {}
                }
            }
        }
        for (outward, line) in &self.rails {
            let first = line[0] + self.origin;
            let first = road.nearest(first.x, first.z).0 - start;
            let mut points = None;
            for i in (0..line.len()).filter(|&i| within(first + i as f32)) {
                let points = points.get_or_insert_with(|| local(line));
                rows::rail(&mut parts, points, *outward, i);
            }
        }
        let any = parts.iter().any(|p| !p.indices.is_empty());
        any.then_some((foot, parts))
    }
}

#[derive(Default)]
struct Standing {
    plans: HashMap<i64, Plan>,
    there: HashMap<(i64, i32), Vec<Entity>>,
}

/// Has what stands near the car, a stretch a frame, and drops what's behind.
fn put_up(
    mut commands: Commands,
    (drive, road): (Res<Drive>, Res<TheRoad>),
    (surfaces, whole): (Res<Surfaces>, Res<Whole>),
    mut meshes: ResMut<Assets<Mesh>>,
    mut lie: ResMut<Lie>,
    mut standing: Local<Standing>,
) {
    let road = &road.0;
    let Standing { plans, there } = &mut *standing;
    let near = |mile: i64, stretch: i32| {
        let s = mile as f32 * road::MILE + stretch as f32 * STRETCH;
        s + STRETCH > drive.s - BEHIND && s < drive.s + AHEAD
    };
    there.retain(|&(mile, stretch), things| {
        let stays = near(mile, stretch);
        if !stays {
            things.iter().for_each(|&e| commands.entity(e).despawn());
        }
        stays
    });
    let miles = road.index_at(drive.s - BEHIND)..=road.index_at(drive.s + AHEAD);
    plans.retain(|mile, _| miles.contains(mile));
    let first = there.is_empty();
    for mile in miles {
        for stretch in 0..(road::MILE / STRETCH).ceil() as i32 {
            if !near(mile, stretch) || there.contains_key(&(mile, stretch)) {
                continue;
            }
            let plan = plans
                .entry(mile)
                .or_insert_with(|| Plan::new(&road.placed(mile)));
            let mut things = vec![];
            for (at, along) in plan.alone(stretch) {
                let Some((_, mesh, look)) = whole.0.iter().find(|w| w.0 == along) else {
                    continue;
                };
                let sun = lie.sun(road, at.x, at.z) * lie.woods(at.x, at.y + 0.5, at.z, 2.0);
                let tag = [sun * 255.0, 100.0, 255.0, 255.0].map(|n| n as u8);
                let thing = commands.spawn((
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(look.clone()),
                    MeshTag::new(u32::from_le_bytes(tag)),
                    Transform::from_translation(at),
                ));
                things.push(thing.id());
            }
            let built = plan.build(road, mile as f32 * road::MILE, stretch);
            if let Some((foot, parts)) = built {
                let sun = lie.sun(road, foot.x, foot.z);
                let woods = lie.woods(foot.x, foot.y + 2.0, foot.z, 4.0);
                let tag = [sun * 255.0, 100.0, woods.max(0.5) * 255.0, 255.0].map(|n| n as u8);
                let many = parts.into_iter().zip(&surfaces.0);
                for (part, surface) in many.filter(|(part, _)| !part.indices.is_empty()) {
                    let thing = commands.spawn((
                        Mesh3d(meshes.add(part.mesh())),
                        MeshMaterial3d(surface.clone()),
                        MeshTag::new(u32::from_le_bytes(tag)),
                        Transform::from_translation(foot),
                    ));
                    things.push(thing.id());
                }
            }
            there.insert((mile, stretch), things);
            // All at once before the first picture, then one a frame.
            if !first {
                return;
            }
        }
    }
}
