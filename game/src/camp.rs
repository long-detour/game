//! A campsite near the rowing boat of every mile with water: a tent, two logs and a fire. What stands
//! there is in `camp/things.rs`, the fire in `camp.wesl`.

mod things;

use crate::{
    camera::MainCamera,
    drive::{Drive, DriveSet},
    look::{Lit, Live, Weather},
    sound::Around,
    walk,
    world::TheRoad,
};
use bevy::{
    asset::embedded_asset,
    camera::visibility::NoFrustumCulling,
    light::NotShadowCaster,
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};
use road::Road;

pub struct CampPlugin;

impl Plugin for CampPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "camp.wesl");
        app.add_plugins(MaterialPlugin::<Lit<Fire>>::default())
            .init_resource::<Camp>()
            .add_systems(Startup, load)
            .add_systems(Update, (pitch, burn).chain().after(DriveSet));
    }
}

/// Where the fire is, and which way one looks out over the water from it.
pub struct Spot {
    pub fire: Vec3,
    pub view: Vec3,
}

/// Radians from the view over the water to each log, and metres from the fire.
const LOGS: [f32; 2] = [0.9, -0.9];
const LOG_OUT: f32 = 1.55;

impl Spot {
    /// Where one sits on a log: the ground below it.
    pub fn seat(&self, road: &Road, log: usize) -> Vec3 {
        let p = self.fire + Quat::from_rotation_y(LOGS[log]) * self.view * LOG_OUT;
        p.with_y(road.height(p.x, p.z))
    }
}

/// The campsite of a mile, if it has one.
pub fn spot(road: &Road, mile: i64) -> Option<Spot> {
    let placed = road.placed(mile);
    let look = || find(road, mile).map(|spot| (spot.fire - placed.origin, spot.view));
    let (fire, view) = (*placed.finds.fire.get_or_init(look))?;
    let fire = fire + placed.origin;
    Some(Spot { fire, view })
}

/// The most even ground near the boat, dry and not under a tree.
fn find(road: &Road, mile: i64) -> Option<Spot> {
    let water = road.placed(mile).water()?;
    let (boat, away) = walk::shore(road, mile)?;
    let mut near = vec![];
    let mut best: Option<(f32, Vec3)> = None;
    for r in 3..16 {
        for k in 0..24 {
            let out = Quat::from_rotation_y(k as f32 * std::f32::consts::TAU / 24.0) * away;
            let p = boat + out * (r as f32 * 3.0);
            let p = p.with_y(road.height(p.x, p.z));
            road.solids_near(p.x, p.z, 7.0, &mut near);
            let (_, lateral) = road.nearest(p.x, p.z);
            if p.y < water + 0.7 || !near.is_empty() || lateral.abs() < 14.0 {
                continue;
            }
            // Not on the way to the boat.
            let by = p - boat;
            if by.dot(away) < 0.0 && by.cross(away).y.abs() < 6.0 {
                continue;
            }
            // Rather a little less even than far from the boat.
            let bad = things::uneven(road, p) + 0.012 * r as f32;
            if best.is_none_or(|best| bad < best.0) {
                best = Some((bad, p));
            }
        }
    }
    best.map(|(_, fire)| Spot { fire, view: away })
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct Fire {}

impl Material for Fire {
    fn vertex_shader() -> ShaderRef {
        "embedded://long_detour/camp.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://long_detour/camp.wesl".into()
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

#[derive(Resource, Default)]
pub struct Camp {
    /// The ground below each log one can sit on.
    pub seats: Vec<Vec3>,
    flames: Handle<Lit<Fire>>,
    cloth: Handle<StandardMaterial>,
    mile: Option<i64>,
    there: Option<(Entity, Vec3)>,
}

fn load(
    mut camp: ResMut<Camp>,
    live: Res<Live>,
    mut flames: ResMut<Assets<Lit<Fire>>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    road: Res<TheRoad>,
) {
    // Looked for now, all of them, and not in the frame in which a mile begins.
    for mile in 0..road.0.len() as i64 {
        spot(&road.0, mile);
    }
    camp.flames = flames.add(live.lit(Fire {}));
    camp.cloth = materials.add(StandardMaterial {
        perceptual_roughness: 0.9,
        reflectance: 0.2,
        cull_mode: None,
        double_sided: true,
        ..default()
    });
}

/// Lumens, as the car's lamps have them.
const BRIGHT: f32 = 5.5e5;

/// Puts it up in the mile you come to, and takes the last one down.
fn pitch(
    mut commands: Commands,
    drive: Res<Drive>,
    road: Res<TheRoad>,
    mut camp: ResMut<Camp>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let mile = road.0.index_at(drive.s);
    if camp.mile == Some(mile) {
        return;
    }
    camp.mile = Some(mile);
    camp.seats.clear();
    if let Some((old, _)) = camp.there.take() {
        commands.entity(old).despawn();
    }
    let Some(spot) = spot(&road.0, mile) else {
        return;
    };
    let fire = commands
        .spawn((
            Mesh3d(meshes.add(things::stands(&road.0, &spot))),
            MeshMaterial3d(camp.cloth.clone()),
            Transform::from_translation(spot.fire),
        ))
        .with_children(|camp_| {
            camp_.spawn((
                Mesh3d(meshes.add(things::burns(&road.0, &spot))),
                MeshMaterial3d(camp.flames.clone()),
                NotShadowCaster,
                // Also when it's behind you: its shader is ready before you first see it.
                NoFrustumCulling,
            ));
            camp_.spawn((
                PointLight {
                    color: Color::linear_rgb(1.0, 0.42, 0.13),
                    intensity: 0.0,
                    range: 14.0,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_xyz(0.0, 0.7, 0.0),
            ));
        })
        .id();
    camp.there = Some((fire, spot.fire));
    camp.seats = [0, 1].map(|log| spot.seat(&road.0, log)).into();
}

/// How far one hears it, metres.
const HEARD: f32 = 28.0;

/// Its light on the tent and on whatever comes near, and its crackle.
fn burn(
    camp: Res<Camp>,
    weather: Res<Weather>,
    camera: Single<&Transform, With<MainCamera>>,
    children: Query<&Children>,
    mut lights: Query<&mut PointLight>,
    mut around: ResMut<Around>,
) {
    around.now.fire = 0.0;
    let Some((camp, fire)) = camp.there else {
        return;
    };
    let far = camera.translation.distance(fire);
    around.now.fire = (1.0 - far / HEARD).max(0.0).powi(2);
    // Steady, and only when it changes.
    let dark = weather.night.max(0.6 * weather.cloud);
    let bright = if far < 200.0 {
        (0.1 + 0.9 * dark) * BRIGHT
    } else {
        0.0
    };
    for child in children.iter_descendants(camp) {
        if let Ok(mut light) = lights.get_mut(child)
            && (light.intensity - bright).abs() > 0.004 * BRIGHT
        {
            light.intensity = bright;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_shore_has_level_ground_for_it() {
        let road = Road::default();
        for mile in 0..road.len() as i64 {
            let spot = spot(&road, mile);
            assert_eq!(spot.is_some(), road.placed(mile).water().is_some());
            let Some(spot) = spot else { continue };
            let (boat, _) = walk::shore(&road, mile).unwrap();
            let (uneven, far) = (things::uneven(&road, spot.fire), boat.distance(spot.fire));
            let (s, out) = road.nearest(spot.fire.x, spot.fire.z);
            println!(
                "camp {}: {far:.0} m from the boat, {uneven:.2} m uneven, at {} ({s:.0}, {out:.0})",
                mile + 1,
                spot.fire
            );
            assert!(uneven < 1.2 && far < 50.0);
            // A lap later it's the same place of the same mile.
            let lap = road.len() as i64;
            let later = super::spot(&road, mile + lap).unwrap().fire;
            let moved = road.placed(mile + lap).origin - road.placed(mile).origin;
            assert!(later.distance(spot.fire + moved) < 0.01);
        }
    }
}
