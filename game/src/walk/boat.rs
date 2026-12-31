//! A rowing boat lies at the nearest shore of every mile with water. F beside it, and you row: the
//! keys you walk with are the oars. How it goes is in `boat/float.rs`, how it looks in `boat/hull.rs`.

mod float;
mod hull;

use super::{Controls, Walk, legs::Legs};
use crate::{
    camera::MainCamera, drive::Drive, lake::Stirred, shot::Shot, sound::Around, world::TheRoad,
};
use bevy::prelude::*;
use float::Float;
use road::Road;

#[derive(Resource, Default)]
pub struct Boat {
    float: Float,
    /// The mile it belongs to, if one that you've come to has water.
    mile: Option<i64>,
    pub aboard: bool,
    lies: bool,
}

/// How far from its middle you can get in, and where dry enough land may be to get out, metres.
const REACH: f32 = 5.0;
const STEP: f32 = 4.5;
/// You get out where it's no deeper than this.
const WADES: f32 = 0.6;
/// It lies where the water is this deep, metres: afloat, and as near to dry land as that goes.
const LIES: f32 = 0.24;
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
                    let float = Float::new(
                        (p + away * 0.5).with_y(water),
                        (-away.x).atan2(-away.z) + 0.5,
                    );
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

/// Where the boat of a mile lies, and which way the water is.
pub fn shore(road: &Road, mile: i64) -> Option<(Vec3, Vec3)> {
    home(road, mile).map(|float| (float.at, float.ahead()))
}

impl Boat {
    pub fn near(&self, legs: &Legs) -> bool {
        self.lies && self.float.at.with_y(0.0).distance(legs.at.with_y(0.0)) < REACH
    }

    /// The nearest place to get out, if there's one.
    pub fn landing(&self, road: &Road) -> Option<Vec3> {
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

/// `--row out,turn,pitch`: a picture from the boat, so many metres out on the water.
pub fn begin(
    shot: Res<Shot>,
    road: Res<TheRoad>,
    mut drive: ResMut<Drive>,
    mut walk: ResMut<Walk>,
    mut boat: ResMut<Boat>,
) {
    let Some([out, turn, pitch]) = shot.row else {
        return;
    };
    let mile = road.0.index_at(drive.s);
    let Some(float) = home(&road.0, mile) else {
        return;
    };
    (boat.mile, boat.float, boat.lies) = (Some(mile), float, true);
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
    let dips = boat.float.step(dt, wish, |p| depth(&road.0, p));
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::walk::legs::Wish;

    /// Every mile with water has one, afloat, near enough to walk to, and with land beside it.
    #[test]
    fn it_lies_where_you_can_get_in() {
        let road = Road::default();
        let mut boats = 0;
        for mile in 0..road.len() as i64 {
            let found = home(&road, mile);
            assert_eq!(found.is_some(), road.placed(mile).water().is_some());
            let Some(float) = found else { continue };
            boats += 1;
            let away = road.nearest(float.at.x, float.at.z).1.abs();
            let s = road.nearest(float.at.x, float.at.z).0;
            println!("mile {}: {away:.0} m from {s:.0}, {}", mile + 1, float.at);
            assert!((10.0..200.0).contains(&away));
            assert!(depth(&road, float.at) > 0.2);
            let dry = (0..60).map(|r| r as f32 * 0.25).find(|r| {
                (0..24).any(|k| {
                    let out = Quat::from_rotation_y(k as f32 * 0.262) * Vec3::X * *r;
                    depth(&road, float.at + out) < 0.0
                })
            });
            println!("  dry land {dry:?} m from its middle");
            assert!(
                dry.is_some_and(|dry| dry < REACH + 3.5),
                "one wades too far to it"
            );
            let boat = Boat {
                float,
                lies: true,
                ..default()
            };
            let land = boat.landing(&road).expect("land to step on");
            assert!(land.distance(float.at) < STEP + 0.6);
        }
        assert!(boats >= 2);
    }

    /// From where it lies to every lighthouse, at the oars, and out on the island.
    #[test]
    fn rows_to_the_lighthouse() {
        let road = Road::default();
        for mile in 0..road.len() as i64 {
            let placed = road.placed(mile);
            let mut props = placed.props().iter();
            let Some(tower) = props.find(|p| p.kind == road::Kind::Lighthouse) else {
                continue;
            };
            let tower = placed.origin + tower.pos;
            let mut float = home(&road, mile).unwrap();
            let mut seconds = 0.0;
            while float.at.distance(tower) > 32.0 && seconds < 240.0 {
                let to = (tower - float.at).with_y(0.0).normalize();
                let right = -float.ahead().cross(to).y;
                let wish = Wish {
                    to: Vec2::new((right * 2.0).clamp(-1.0, 1.0), 1.0),
                    ..default()
                };
                float.step(1.0 / 30.0, wish, |p| depth(&road, p));
                seconds += 1.0 / 30.0;
            }
            // On until it touches the ground.
            for _ in 0..300 {
                let ahead = Wish {
                    to: Vec2::Y,
                    ..default()
                };
                float.step(1.0 / 30.0, ahead, |p| depth(&road, p));
            }
            println!("rowed to the lighthouse in {seconds:.0} s");
            assert!(seconds < 150.0, "stuck at {}", float.at);
            let boat = Boat {
                float,
                lies: true,
                ..default()
            };
            let land = boat.landing(&road).expect("land to step on");
            assert!(land.distance(tower) < 40.0);
        }
    }
}
