//! What breaks off or flies when a car hits it: cones, posts and signs. The car doesn't feel them, so
//! that a crash that's watched again goes the same way.

use super::{
    kinds::{KINDS, Thing, thing},
    parts::Parts,
    things,
};
use crate::{
    dents::Ears,
    drive::{Drive, DriveSet},
    replay::Tape,
    sound::Around,
    traffic::Others,
    tumble::Body,
    world::TheRoad,
};
use bevy::{platform::collections::HashMap, prelude::*};
use car::Car;
use road::{Kind, Placed};

pub struct KnockedPlugin;

impl Plugin for KnockedPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (put_back, knock).chain().after(DriveSet));
    }
}

/// How one of them looks: the thing itself, and what's written on it, from the mile's sheet.
fn look(kind: Kind, thing: &Thing) -> (Mesh, Option<Mesh>) {
    let (mut solid, mut faces) = (Parts::default(), Parts::default());
    let (parts, on_it) = (&mut solid, &mut faces);
    let place = Transform::from_xyz(0.0, -thing.middle, 0.0);
    match kind {
        Kind::Cone => things::cone(parts, place),
        Kind::Post => things::post(parts, place),
        Kind::BendLeft | Kind::BendRight => {
            things::bend_sign(parts, on_it, place, kind == Kind::BendLeft);
        }
        Kind::ChevronLeft | Kind::ChevronRight => {
            things::chevron(parts, on_it, place, kind == Kind::ChevronLeft);
        }
        Kind::Detour => things::detour(parts, on_it, place),
        _ => {}
    }
    let written = !faces.positions.is_empty();
    (solid.mesh(), written.then(|| faces.mesh()))
}

/// The meshes of each kind, all made at the start: each costs the graphics card a few new buffers, and
/// nobody should wait for those on the road.
pub struct Looks {
    kinds: HashMap<Kind, (Handle<Mesh>, Option<Handle<Mesh>>)>,
    material: Handle<StandardMaterial>,
}

impl Looks {
    pub fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        let kinds = KINDS.into_iter().filter_map(|kind| {
            let (solid, faces) = look(kind, thing(kind)?);
            let faces = faces.map(|faces| meshes.add(faces));
            Some((kind, (meshes.add(solid), faces)))
        });
        Self {
            kinds: kinds.collect(),
            material: materials.add(StandardMaterial {
                perceptual_roughness: 0.58,
                ..default()
            }),
        }
    }

    /// Puts up everything of this mile that can be knocked over; they're in its own coordinates.
    pub fn put_up(
        &self,
        commands: &mut ChildSpawnerCommands,
        mile: &Placed,
        sheet: &Handle<StandardMaterial>,
    ) {
        for prop in mile.props() {
            let (Some(thing), Some((solid, faces))) =
                (thing(prop.kind), self.kinds.get(&prop.kind))
            else {
                continue;
            };
            // Nobody puts cones down all the same way round.
            let askew = if prop.kind == Kind::Cone {
                prop.variety - 0.5
            } else {
                0.0
            };
            let home = Transform::from_translation(prop.pos + Vec3::Y * thing.middle)
                .with_rotation(Quat::from_rotation_y(prop.yaw + askew));
            let mut it = commands.spawn((
                Knocked::new(thing, prop.variety, home),
                home,
                Mesh3d(solid.clone()),
                MeshMaterial3d(self.material.clone()),
            ));
            if let Some(faces) = faces {
                it.with_child((Mesh3d(faces.clone()), MeshMaterial3d(sheet.clone())));
            }
        }
    }
}

/// On each of them.
#[derive(Component)]
pub struct Knocked {
    thing: &'static Thing,
    /// 0 to 1, for telling one from the next.
    variety: f32,
    body: Body,
    /// Where it was put up.
    home: Transform,
    /// When it was hit, in the game's seconds, and where it was until then.
    hit: f32,
    from: Transform,
}

/// Seconds. A crash can be watched again for eight, and from about two before it.
const LONG_AGO: f32 = 11.0;

impl Knocked {
    fn new(thing: &'static Thing, variety: f32, home: Transform) -> Self {
        let body = Body {
            still: f32::MAX,
            ..default()
        };
        Self {
            thing,
            variety,
            body,
            home,
            hit: f32::MIN,
            from: home,
        }
    }

    fn strike(&mut self, now: f32, at: Transform, body: Body) {
        // The first of several hits is where it was before all of them.
        if now - self.hit > LONG_AGO {
            (self.hit, self.from) = (now, at);
        }
        self.body = body;
    }

    /// Where it was before the crash that's watched again, if it has moved since.
    fn back(&mut self, now: f32) -> Option<Transform> {
        if now - self.hit > LONG_AGO {
            return None;
        }
        let from = self.from;
        *self = Self {
            from,
            ..Self::new(self.thing, self.variety, self.home)
        };
        Some(from)
    }

    /// What a car does to it if they touch: how it moves then, and how hard that was in m/s.
    fn hit(&self, car: &Car, at: &Transform) -> Option<(Body, f32)> {
        /// Half a car, and a bit for the thing.
        const HALF: Vec3 = Vec3::new(1.0, 0.75, 2.3);
        let (thing, body, variety) = (self.thing, &self.body, self.variety);
        let lever = at.rotation * Vec3::Y * (thing.struck - thing.middle);
        let arm = at.translation + lever - car.pos;
        if arm.length_squared() > HALF.length_squared() {
            return None;
        }
        let local = car.rot.inverse() * arm;
        let inside = HALF - local.abs();
        if inside.min_element() <= 0.0 {
            return None;
        }
        // Out by the shortest way; from the front it slips off to the side it's nearer to.
        let out = if inside.x < inside.z {
            Vec3::X * local.x.signum()
        } else {
            Vec3::new(local.x * 0.45, 0.0, local.z.signum())
        };
        let out = (car.rot * out).with_y(0.0).normalize_or_zero();
        let going = body.vel + body.ang.cross(lever);
        let into = (car.vel + car.ang.cross(arm) - going).dot(out);
        if into <= 0.3 {
            return None;
        }
        // The farther from its middle it's struck, the more it turns instead of going along.
        let turns = lever.cross(out).length_squared() / thing.shape.inertia;
        let push = out * into * (1.15 + 0.2 * variety) / (1.0 + turns);
        // A car's nose slopes, and never two of them the same way.
        let lift = Vec3::Y * into.min(20.0) * (0.12 + 0.14 * variety);
        let twist = Vec3::new(variety - 0.5, 0.0, 0.5 - variety) * 0.04;
        let body = Body {
            vel: body.vel + push + lift,
            ang: body.ang + (lever + twist).cross(push) / thing.shape.inertia,
            still: 0.0,
        };
        Some((body, into))
    }
}

/// When a crash is watched again, they're back where they were before it, standing or lying.
/// When a mile is begun again, all of them stand.
fn put_back(time: Res<Time>, tape: Res<Tape>, mut all: Query<(&mut Knocked, &mut Transform)>) {
    if !tape.rewound && !tape.restarted {
        return;
    }
    for (mut it, mut at) in &mut all {
        if tape.restarted {
            *it = Knocked::new(it.thing, it.variety, it.home);
            at.set_if_neq(it.home);
        } else if let Some(from) = it.back(time.elapsed_secs()) {
            *at = from;
        }
    }
}

/// Cars knock them over, and those that were hit tumble until they lie still.
fn knock(
    time: Res<Time>,
    (drive, others, road): (Res<Drive>, Res<Others>, Res<TheRoad>),
    mut around: ResMut<Around>,
    miles: Query<&Transform, Without<Knocked>>,
    mut all: Query<(&mut Knocked, &mut Transform, &ChildOf)>,
) {
    let dt = time.delta_secs();
    if dt == 0.0 {
        return;
    }
    for (mut it, mut at, mile) in &mut all {
        let Ok(mile) = miles.get(mile.parent()) else {
            continue;
        };
        // It's in its mile's coordinates, and cars are in the world's.
        let mut there = at.with_translation(at.translation + mile.translation);
        let cars = others.0.others.iter().map(|other| &other.car);
        for car in cars.chain([&drive.car]) {
            let Some((body, hard)) = it.hit(car, &there) else {
                continue;
            };
            it.strike(time.elapsed_secs(), *at, body);
            let (near, right) = Ears::of(&drive).hear(there.translation);
            let (hard, smash) = ((hard / 15.0).min(1.0), &mut around.smash);
            smash.metal += it.thing.metal * hard * hard * near;
            smash.plastic = smash.plastic.max(hard * near);
            smash.right = right;
        }
        if !it.body.rests() {
            let shape = &it.thing.shape;
            it.body.pass(&mut there, shape, &*road, dt);
            *at = there.with_translation(there.translation - mile.translation);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        super::kinds::{BEND, CHEVRON, CONE, DETOUR, POST},
        *,
    };
    use crate::tumble::Flat;

    const ALL: [(&str, &Thing); 5] = [
        ("cone", &CONE),
        ("post", &POST),
        ("bend sign", &BEND),
        ("arrow", &CHEVRON),
        ("detour board", &DETOUR),
    ];

    /// Half a metre off the car's middle, at each speed: it flies, and lies still in the end.
    #[test]
    fn what_is_hit_flies_and_comes_to_rest() {
        for (name, thing) in ALL {
            for speed in [2.0, 8.0, 22.0, 45.0] {
                let mut car = Car::new(Vec3::ZERO, Vec3::NEG_Z, Vec3::Y);
                car.vel = Vec3::NEG_Z * speed;
                let mut at = Transform::from_xyz(0.5, thing.middle, -2.2);
                let start = at;
                let mut it = Knocked::new(thing, 0.5, at);
                (it.body, _) = it.hit(&car, &at).expect("a hit");
                let (mut time, mut highest) = (0.0, 0.0f32);
                while !it.body.rests() {
                    it.body.pass(&mut at, &thing.shape, &Flat, 1.0 / 60.0);
                    time += 1.0 / 60.0;
                    highest = highest.max(at.translation.y);
                    assert!(time < 15.0, "{name} still moves: {:?}", it.body);
                }
                let far = at.translation.distance(start.translation);
                let up = (at.rotation * Vec3::Y).y;
                println!(
                    "{name}, {speed} m/s: {far:.1} m on after {time:.1} s, highest {highest:.1} m, up {up:.2}"
                );
                assert!(at.translation.y > -0.01 && highest < 5.0 && far < 90.0);
                assert!(speed < 5.0 || up < 0.5, "{name} still stands");
            }
        }
    }

    #[test]
    fn one_that_nobody_touches_stays() {
        let mut car = Car::new(Vec3::ZERO, Vec3::NEG_Z, Vec3::Y);
        car.vel = Vec3::NEG_Z * 20.0;
        for (name, thing) in ALL {
            let beside = Transform::from_xyz(1.2, thing.middle, 0.0);
            let it = Knocked::new(thing, 0.5, beside);
            assert!(it.hit(&car, &beside).is_none(), "{name}");
        }
    }

    /// One is knocked over, lies there for a while, and is hit again right before a crash.
    #[test]
    fn a_replay_puts_it_back_where_it_lay() {
        let place = |x| Transform::from_xyz(x, 0.0, 0.0);
        let mut cone = Knocked::new(&CONE, 0.5, place(0.0));
        assert_eq!(cone.back(50.0), None, "nobody has touched it");
        cone.strike(100.0, place(0.0), Body::default());
        assert_eq!(cone.back(130.0), None, "it was lying there already");
        cone.strike(130.0, place(9.0), Body::default());
        cone.strike(131.0, place(12.0), Body::default());
        assert_eq!(cone.back(135.0), Some(place(9.0)));
        assert!(cone.body.rests() && cone.back(136.0).is_none());
    }

    /// One that's forgotten there wouldn't be drawn at all.
    #[test]
    fn every_kind_has_its_mesh() {
        let road = TheRoad::default();
        for index in 0..road.0.len() as i64 {
            for prop in road.0.placed(index).props() {
                let known = KINDS.contains(&prop.kind);
                assert_eq!(known, thing(prop.kind).is_some(), "{:?}", prop.kind);
            }
        }
    }
}
