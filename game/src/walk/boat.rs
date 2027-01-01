//! A rowing boat lies at the nearest shore of every mile with water. F beside it, and you row: the
//! keys you walk with are the oars. How it goes is in `boat/float.rs`, how it looks in `boat/hull.rs`.

mod float;
mod hull;
#[cfg(test)]
mod tests;

use super::{Controls, Walk, jetty::Jetty, legs::Legs};
use crate::{
    camera::MainCamera, drive::Drive, lake::Stirred, look::leaves_out, shot::Shot, sound::Around,
    world::TheRoad,
};
use bevy::prelude::*;
use float::Float;
use road::Road;

#[derive(Resource, Default)]
pub struct Boat {
    float: Float,
    /// The mile it belongs to, if one that you've come to has water.
    mile: Option<i64>,
    /// What leads to it.
    pub jetty: Option<Jetty>,
    pub aboard: bool,
    lies: bool,
}

/// How far from its middle you can get in, and where dry enough land may be to get out, metres.
const REACH: f32 = 3.2;
const STEP: f32 = 4.5;
/// You get out where it's no deeper than this.
const WADES: f32 = 0.6;
/// It lies where the water is this deep, metres.
const LIES: f32 = 0.45;
/// Your eyes, when you sit.
const EYES: Vec3 = Vec3::new(0.0, 1.0, 0.5);
/// Farther away nobody sees it.
const SEEN: f32 = 450.0;

/// How deep the water is at `p`; less than 0 is dry.
fn depth(road: &Road, p: Vec3) -> f32 {
    let water = road.placed(road.index_of(p.z)).water();
    water.map_or(-1.0, |water| water - road.height(p.x, p.z))
}

/// Where it lies in a mile, if there's water.
fn home(road: &Road, mile: i64) -> Option<Float> {
    let placed = road.placed(mile);
    let look = || find(road, mile).map(|float| (float.at - placed.origin, float.yaw));
    let (at, yaw) = (*placed.finds.boat.get_or_init(look))?;
    Some(Float::new(at + placed.origin, yaw))
}

/// Where the shore of a mile is nearest to the road, with a way down that can be walked.
fn find(road: &Road, mile: i64) -> Option<Float> {
    let water = road.placed(mile).water()?;
    let mut best: Option<(f32, Float)> = None;
    for k in 2..30 {
        let s = (mile as f32 + k as f32 / 32.0) * road::MILE;
        for side in [-1.0, 1.0] {
            let most = best.map_or(240.0, |best| best.0);
            let mut out = 8.0;
            let mut before = f32::MIN;
            while out < most {
                let p = road.beside(s, side * out);
                let high = road.height(p.x, p.z);
                if before - high > 1.7 {
                    // Too steep.
                    break;
                }
                if high < water - LIES {
                    let away = road.at(s).right * side;
                    let float =
                        Float::new((p + away * 0.5).with_y(water), (-away.x).atan2(-away.z));
                    best = Some((out, float));
                    break;
                }
                before = high;
                out += 2.0;
            }
        }
    }
    best.map(|best| best.1)
}

/// What leads from dry land to a boat that lies there.
fn jetty(road: &Road, float: &Float) -> Option<Jetty> {
    Jetty::to(road, float.at, float.ahead())
}

/// Where the boat of a mile lies, and which way the water is.
pub fn shore(road: &Road, mile: i64) -> Option<(Vec3, Vec3)> {
    home(road, mile).map(|float| (float.at, float.ahead()))
}

impl Boat {
    /// Where it is on the waves, and how it leans; if there's one.
    pub fn pose(&self, lake: &Stirred) -> Option<(Vec3, Quat)> {
        let lifts = lake.lifts(self.float.at);
        self.lies.then(|| self.float.pose(lifts))
    }

    pub fn near(&self, legs: &Legs) -> bool {
        self.lies && self.float.at.with_y(0.0).distance(legs.at.with_y(0.0)) < REACH
    }

    /// The nearest place to get out, if there's one.
    pub fn landing(&self, road: &Road) -> Option<Vec3> {
        let step = self.jetty.map(|jetty| jetty.step(self.float.at));
        if let Some(step) =
            step.filter(|p| p.with_y(0.0).distance(self.float.at.with_y(0.0)) < STEP)
        {
            return Some(step);
        }
        (3..=(STEP * 2.0) as u32)
            .flat_map(|r| (0..12).map(move |k| (r as f32 * 0.5, k as f32 * 0.524)))
            .map(|(r, turn)| self.float.at + Quat::from_rotation_y(turn) * Vec3::X * r)
            .find(|p| {
                let deep = depth(road, *p);
                deep < WADES && deep > -1.2
            })
            .map(|p| p.with_y(road.height(p.x, p.z)))
    }

    /// F: in if you're out, and out if there's land.
    pub fn board(&mut self, walk: &mut Walk, road: &Road) {
        if self.aboard {
            let Some(land) = self.landing(road) else {
                return;
            };
            (walk.legs.at, walk.legs.going) = (land, Vec3::ZERO);
            self.aboard = false;
        } else {
            self.aboard = true;
            walk.legs.yaw = self.float.yaw;
            walk.legs.pitch = -0.05;
        }
        walk.since = 0.0;
    }
}

#[derive(Component)]
pub struct Hull;
/// 0 the left one.
#[derive(Component)]
pub struct Oar(usize);

pub fn build(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let paint = MeshMaterial3d(materials.add(StandardMaterial {
        perceptual_roughness: 0.55,
        reflectance: 0.4,
        cull_mode: None,
        double_sided: true,
        ..default()
    }));
    let oar = Mesh3d(meshes.add(hull::oar()));
    commands
        .spawn((
            Hull,
            Mesh3d(meshes.add(hull::boat())),
            paint.clone(),
            Transform::default(),
            Visibility::Hidden,
        ))
        .with_children(|boat| {
            for side in 0..2 {
                boat.spawn((Oar(side), oar.clone(), paint.clone(), Transform::default()));
            }
        });
}

/// `--row out,turn,pitch`: a picture from the boat, so many metres out on the water. `?try=boat` in the
/// page's address starts in it, too.
pub fn begin(
    shot: Option<Res<Shot>>,
    road: Res<TheRoad>,
    mut drive: ResMut<Drive>,
    mut walk: ResMut<Walk>,
    mut boat: ResMut<Boat>,
) {
    let from_page = || leaves_out("boat").then_some([20.0, 0.0, 0.0]);
    let Some([out, turn, pitch]) = shot.map_or_else(from_page, |shot| shot.row) else {
        return;
    };
    let mile = road.0.index_at(drive.s);
    let Some(float) = home(&road.0, mile) else {
        return;
    };
    (boat.mile, boat.lies, boat.jetty) = (Some(mile), true, jetty(&road.0, &float));
    boat.float = float;
    let away = float.ahead();
    boat.float.at += away * out;
    super::out(&mut drive, &mut walk);
    boat.board(&mut walk, &road.0);
    walk.since = 9.0;
    walk.legs.yaw -= turn.to_radians();
    walk.legs.pitch = pitch.to_radians();
}

/// It waits at the shore of the mile you're in, and is back there when you come again.
pub fn lie(drive: Res<Drive>, road: Res<TheRoad>, mut boat: ResMut<Boat>) {
    let mile = road.0.index_at(drive.s);
    if boat.aboard || boat.mile == Some(mile) {
        return;
    }
    boat.mile = Some(mile);
    let home = home(&road.0, mile);
    boat.lies = home.is_some();
    boat.jetty = home.and_then(|float| jetty(&road.0, &float));
    boat.float = home.unwrap_or_default();
}

/// Whether a car runs into the boat, whose middle is this far from the car's.
fn touches(car: &car::Car, by: Vec3) -> bool {
    let local = (car.rot.inverse() * by).abs();
    local.x < 1.5 && local.z < 3.0
}

pub fn row(
    controls: Controls,
    (road, time): (Res<TheRoad>, Res<Time<Virtual>>),
    (drive, lake): (Res<Drive>, Res<Stirred>),
    mut around: ResMut<Around>,
    mut walk: ResMut<Walk>,
    mut boat: ResMut<Boat>,
) {
    let dt = time.delta_secs().min(0.05);
    if !boat.lies || dt == 0.0 {
        return;
    }
    let (by, car) = (boat.float.at - drive.car.pos, &drive.car);
    if car.water.under > 0.0 && by.length_squared() < 16.0 && touches(car, by) {
        around.smash.plastic = around.smash.plastic.max((car.vel.length() / 8.0).min(1.0));
        boat.float.shoved(car.pos, car.vel);
    }
    // Put back on the road, in the car.
    boat.aboard &= drive.empty;
    let (wish, turn) = controls.wish(dt);
    let wish = if boat.aboard { wish } else { default() };
    let before = boat.float.yaw;
    let jetty = boat.jetty;
    let dips = boat.float.step(dt, wish, |p| {
        let blocked = jetty.is_some_and(|jetty| jetty.top(p, 0.05).is_some());
        if blocked { -1.0 } else { depth(&road.0, p) }
    });
    if !boat.aboard {
        return;
    }
    walk.since += dt;
    let (at, turned) = boat.float.pose(lake.lifts(boat.float.at));
    let legs = &mut walk.legs;
    legs.yaw += turn.x + boat.float.yaw - before;
    legs.pitch = (legs.pitch + turn.y).clamp(-1.4, 1.4);
    legs.at = at;
    walk.sits = at + turned * EYES;
    if let Some(hard) = dips {
        around.now.step = hard * 0.8;
        around.now.soft = 3.0;
    }
    around.now.away = at.distance(drive.car.pos);
}

pub fn show(
    (boat, lake): (Res<Boat>, Res<Stirred>),
    camera: Single<&Transform, (With<MainCamera>, Without<Hull>, Without<Oar>)>,
    hull: Single<(&mut Transform, &mut Visibility), With<Hull>>,
    mut oars: Query<(&Oar, &mut Transform), Without<Hull>>,
) {
    let (mut place, mut visible) = hull.into_inner();
    let near = boat.lies && camera.translation.distance(boat.float.at) < SEEN;
    visible.set_if_neq(if near {
        Visibility::Visible
    } else {
        Visibility::Hidden
    });
    if !near {
        return;
    }
    let (at, turned) = boat.float.pose(lake.lifts(boat.float.at));
    *place = Transform::from_translation(at).with_rotation(turned);
    for (oar, mut lies) in &mut oars {
        let Vec2 { x: ahead, y: down } = boat.float.lies[oar.0];
        // The left one is the right one, turned round.
        let side = if oar.0 == 0 { -1.0 } else { 1.0 };
        let round = Quat::from_rotation_y(if oar.0 == 0 {
            std::f32::consts::PI
        } else {
            0.0
        });
        *lies = Transform::from_translation(hull::LOCK * Vec3::new(side, 1.0, 1.0)).with_rotation(
            Quat::from_rotation_y(ahead * side) * Quat::from_rotation_z(-down * side) * round,
        );
    }
}
