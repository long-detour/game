//! A train on the far shore, wherever there's water: it sets out when you do, and keeps you company
//! for a while. By day it's small and far away; at night it's a row of lit windows and their streaks
//! on the water. One hears it a moment later, as sound takes its time. Nobody can ride it (yet).

mod coach;
mod line;

use crate::{
    drive::{Drive, DriveSet},
    look::{Lit, Live},
    shot::Shot,
    sound::Around,
    traffic::Others,
    world::TheRoad,
};
use bevy::{
    asset::embedded_asset,
    light::NotShadowCaster,
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};
use line::Line;

pub struct TrainPlugin;

impl Plugin for TrainPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "train/train.wesl");
        app.add_plugins(MaterialPlugin::<Lit<Lights>>::default())
            .add_systems(Startup, build)
            .add_systems(Update, (run, sound).chain().after(DriveSet));
    }
}

/// An engine, and so many coaches.
const COACHES: usize = 8;
/// From the middle of one to the middle of the next, metres.
const EACH: f32 = 24.6;
/// Metres a second: about as fast as one drives there.
const FAST: f32 = 25.0;
/// Seconds after you've come to the mile, and between one train and the next.
const FIRST: f32 = 9.0;
const NEXT: f32 = 170.0;
/// So far behind you there's still land, metres.
const BEHIND: f32 = 270.0;
/// Metres a second.
const SOUND: f32 = 343.0;

/// Whatever shines: windows, lamps, and what the water makes of them.
#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct Lights {}

impl Material for Lights {
    fn vertex_shader() -> ShaderRef {
        "embedded://long_detour/train/train.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://long_detour/train/train.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        // The shader answers with no cover, so this only adds light.
        AlphaMode::Premultiplied
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

#[derive(Resource)]
struct Train {
    /// For each mile, its rails.
    lines: Vec<Option<Line>>,
    /// What they lie on: which mile it's in, and where it ends.
    bridges: Vec<(usize, f32, Entity)>,
    /// The engine first: each its body and its lights.
    cars: Vec<Entity>,
    /// Where you are, and for how many seconds.
    mile: Option<i64>,
    since: f32,
}

fn build(
    mut commands: Commands,
    (road, live): (Res<TheRoad>, Res<Live>),
    mut meshes: ResMut<Assets<Mesh>>,
    mut plain: ResMut<Assets<StandardMaterial>>,
    mut lights: ResMut<Assets<Lit<Lights>>>,
) {
    let lines: Vec<_> = (0..road.0.len() as i64)
        .map(|mile| Line::find(&road.0, mile))
        .collect();
    let paint = plain.add(StandardMaterial {
        perceptual_roughness: 0.75,
        reflectance: 0.25,
        ..default()
    });
    let shine = lights.add(live.lit(Lights {}));
    let kinds = [true, false].map(|engine| {
        let (body, lights) = coach::car(engine);
        (meshes.add(body), meshes.add(lights))
    });
    let cars = (0..=COACHES)
        .map(|i| {
            let (body, lights) = &kinds[usize::from(i > 0)];
            commands
                .spawn((
                    Mesh3d(body.clone()),
                    MeshMaterial3d(paint.clone()),
                    NotShadowCaster,
                    Visibility::Hidden,
                ))
                .with_child((
                    Mesh3d(lights.clone()),
                    MeshMaterial3d(shine.clone()),
                    // Its streaks lie far from it, on the water.
                    bevy::camera::visibility::NoFrustumCulling,
                    NotShadowCaster,
                ))
                .id()
        })
        .collect();
    let wood = plain.add(StandardMaterial {
        perceptual_roughness: 1.0,
        reflectance: 0.1,
        ..default()
    });
    let mut bridges = vec![];
    for (mile, line) in lines.iter().enumerate() {
        for (end, bridge) in line.iter().flat_map(coach::bridges) {
            let bridge = commands.spawn((
                Mesh3d(meshes.add(bridge)),
                MeshMaterial3d(wood.clone()),
                NotShadowCaster,
                Visibility::Hidden,
            ));
            bridges.push((mile, end, bridge.id()));
        }
    }
    commands.insert_resource(Train {
        lines,
        bridges,
        cars,
        mile: None,
        since: 0.0,
    });
}

/// Where the engine is along the line, after so many seconds in the mile, and which way it goes: 1
/// as you do. Every other one comes back.
fn engine(since: f32, long: f32) -> (f32, f32) {
    let since = since - FIRST;
    let which = (since / NEXT).floor().max(0.0);
    let went = (since - which * NEXT) * FAST;
    if which % 2.0 == 0.0 {
        (went, 1.0)
    } else {
        (long - went, -1.0)
    }
}

/// Where the `i`th of its cars is, if it's on the line.
fn place(line: &Line, (head, way): (f32, f32), i: usize) -> Option<Transform> {
    let middle = head - way * i as f32 * EACH;
    // Before and after, it's behind the hills.
    if middle < EACH || middle > line.long() - EACH {
        return None;
    }
    let (front, back) = (line.at(middle + way * 8.0), line.at(middle - way * 8.0));
    Some(Transform::from_translation((front + back) / 2.0).looking_to(front - back, Vec3::Y))
}

fn run(
    (drive, road, time): (Res<Drive>, Res<TheRoad>, Res<Time<Virtual>>),
    shot: Option<Res<Shot>>,
    mut train: ResMut<Train>,
    mut things: Query<(&mut Transform, &mut Visibility)>,
    mut frames: Local<u32>,
) {
    let train = &mut *train;
    let mile = road.0.index_at(drive.s);
    let which = mile.rem_euclid(road.0.len() as i64) as usize;
    if train.mile != Some(mile) {
        (train.mile, train.since) = (Some(mile), 0.0);
        if let Some(at) = shot.as_ref().and_then(|shot| shot.train) {
            train.since = FIRST + at;
        }
    }
    train.since += time.delta_secs();
    let origin = road.0.placed(mile).origin;
    // Farther back there's no land any more: see look/ground.rs.
    let land = |z: f32| origin.z + z < drive.car.pos.z + BEHIND;
    let mut put = |what: Entity, there: Option<Transform>| {
        let Ok((mut at, mut seen)) = things.get_mut(what) else {
            return;
        };
        seen.set_if_neq(match there {
            Some(_) => Visibility::Visible,
            None => Visibility::Hidden,
        });
        if let Some(mut there) = there {
            there.translation += origin;
            at.set_if_neq(there);
        }
    };
    // Drawn for the first moments in any case, deep down, so that the first train doesn't wait for
    // its shader.
    *frames = frames.saturating_add(1);
    let ready = (*frames < 120).then_some(Transform::from_xyz(0.0, -900.0, 0.0));
    let line = train.lines[which].as_ref();
    let found = line.map(|line| (line, engine(train.since, line.long())));
    for (i, car) in train.cars.iter().enumerate() {
        let there = found.and_then(|(line, engine)| place(line, engine, i));
        let there = there.filter(|there| land(there.translation.z));
        put(*car, there.or(ready));
    }
    for (mile, end, bridge) in &train.bridges {
        // It's made where it lies in the mile.
        let there = *mile == which && land(*end);
        put(*bridge, there.then_some(Transform::IDENTITY));
    }
}

/// How loud its wheels are, 0 to 1, and its horn.
fn sound(
    (drive, road, others): (Res<Drive>, Res<TheRoad>, Res<Others>),
    train: Res<Train>,
    mut around: ResMut<Around>,
) {
    (around.now.train, around.now.whistle) = (0.0, 0.0);
    let Some(mile) = train.mile else { return };
    let Some(line) = &train.lines[mile.rem_euclid(road.0.len() as i64) as usize] else {
        return;
    };
    let origin = road.0.placed(mile).origin;
    let ears = others.0.afoot.unwrap_or(drive.car.pos) - origin;
    let far = |since: f32| {
        let (head, way) = engine(since, line.long());
        let on = |at: f32| (0.0..line.long()).contains(&at);
        let tail = head - way * EACH * COACHES as f32;
        // The nearest part of it that's there.
        let parts = (0..=COACHES).map(|i| head - way * EACH * i as f32);
        let near = parts
            .filter(|at| on(*at))
            .map(|at| line.at(at).distance(ears));
        let near = near.fold(f32::INFINITY, f32::min);
        (near, on(head) || on(tail), head)
    };
    // What one hears now set out a while ago.
    let late = far(train.since).0.min(1500.0) / SOUND;
    let (near, there, head) = far(train.since - late);
    if there && near.is_finite() {
        around.now.train = (260.0 / near.max(260.0)).powf(1.3);
        // Once as it comes out from behind the hills, and once more halfway.
        let blows = |at: f32| (0.0..70.0).contains(&(head - at).abs());
        if blows(120.0) || blows(line.long() * 0.55) {
            around.now.whistle = around.now.train;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_comes_goes_and_comes_back() {
        let road = road::Road::default();
        let line = Line::find(&road, 0).unwrap();
        let there = |since: f32| place(&line, engine(since, line.long()), 0).is_some();
        assert!(!there(1.0) && there(20.0) && there(50.0) && !there(120.0));
        assert!(!there(FIRST + NEXT + 0.1) && there(FIRST + NEXT + 30.0));
        // All of it has gone before the next one comes.
        assert!((line.long() + EACH * COACHES as f32) / FAST < NEXT);
        let (head, way) = engine(FIRST + NEXT + 1.0, line.long());
        assert!(way < 0.0 && (line.long() - head - FAST).abs() < 0.1);
    }

    #[test]
    fn its_cars_hold_together() {
        let road = road::Road::default();
        let line = Line::find(&road, 3).unwrap();
        for t in 25..50 {
            let engine = engine(t as f32, line.long());
            let at = |i| place(&line, engine, i).unwrap();
            for i in 1..=COACHES {
                let (a, b) = (at(i - 1), at(i));
                let gap = a.transform_point(Vec3::Z * EACH / 2.0);
                let gap = gap.distance(b.transform_point(Vec3::NEG_Z * EACH / 2.0));
                assert!(gap < 0.8, "{gap} m between {i} and the one before");
            }
        }
    }
}
