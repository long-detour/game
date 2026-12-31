//! A wooden jetty from dry land to the rowing boat's stern, with a lantern at its end.

use super::Boat;
use crate::roadside::Parts;
use bevy::prelude::*;
use road::Road;

/// Half as wide as it is, metres, and how high over the water.
const HALF: f32 = 0.72;
const HIGH: f32 = 0.42;
/// Over so many metres it rises from the ground.
const RISES: f32 = 2.2;
/// From the boat's middle to its end.
const GAP: f32 = 1.9;
/// So long it is at most.
const LONG: f32 = 18.0;

const PLANKS: [[f32; 3]; 3] = [
    [0.27, 0.215, 0.16],
    [0.235, 0.185, 0.135],
    [0.30, 0.245, 0.185],
];
const POST: [f32; 3] = [0.15, 0.11, 0.075];
const IRON: [f32; 3] = [0.03, 0.03, 0.034];

/// A row of planks from `from`, on the ground, to `to`, over the water.
#[derive(Clone, Copy, Debug)]
pub struct Jetty {
    pub from: Vec3,
    pub to: Vec3,
}

impl Jetty {
    /// Straight behind a boat that lies at `boat` and points `ahead`, out onto the water.
    pub fn to(road: &Road, boat: Vec3, ahead: Vec3) -> Option<Self> {
        let to = boat - ahead * GAP;
        let ground = |r: f32| {
            let p = to - ahead * r;
            p.with_y(road.height(p.x, p.z))
        };
        let dry = (0..(LONG * 4.0) as u32)
            .map(|r| r as f32 * 0.25)
            .find(|&r| ground(r).y > boat.y + 0.1)?;
        Some(Self {
            from: ground(dry.max(1.0) + 0.7),
            to: to + Vec3::Y * HIGH,
        })
    }

    pub fn along(&self) -> Vec3 {
        (self.to - self.from).with_y(0.0).normalize()
    }

    pub fn long(&self) -> f32 {
        (self.to - self.from).with_y(0.0).length()
    }

    /// How high its planks are `t` metres along.
    fn rise(&self, t: f32) -> f32 {
        let k = (t / RISES).clamp(0.0, 1.0);
        // Its first plank lies on the ground.
        let foot = self.from.y + 0.03;
        foot + (self.to.y - foot) * k * k * (3.0 - 2.0 * k)
    }

    /// How high its planks are at `p`, if they reach there; `more` makes it wider all round.
    pub fn top(&self, p: Vec3, more: f32) -> Option<f32> {
        let (by, along) = ((p - self.from).with_y(0.0), self.along());
        let t = by.dot(along);
        let across = (by - along * t).length();
        let on = (-more..=self.long() + more).contains(&t) && across <= HALF + more;
        on.then(|| self.rise(t))
    }

    /// The place on its planks that's nearest to `p`, not quite at the edge.
    pub fn nearest(&self, p: Vec3) -> Vec3 {
        let (by, along) = ((p - self.from).with_y(0.0), self.along());
        let t = by.dot(along);
        let across = (by - along * t).clamp_length_max(HALF - 0.3);
        let t = t.clamp(0.0, self.long() - 0.3);
        (self.from + along * t + across).with_y(self.rise(t))
    }

    /// Where one steps out of a boat at `boat`.
    pub fn step(&self, boat: Vec3) -> Vec3 {
        let along = self.along();
        let t = (boat - self.from).with_y(0.0).dot(along);
        let t = t.clamp(0.4, self.long() - 0.4);
        (self.from + along * t).with_y(self.rise(t))
    }

    /// Looking along it from its foot.
    fn place(&self) -> Transform {
        Transform::from_translation(self.from).looking_to(self.along(), Vec3::Y)
    }

    fn lamp(&self) -> Vec3 {
        Vec3::new(
            HALF + 0.05,
            self.to.y - self.from.y + 1.22,
            -self.long() + 0.12,
        )
    }

    fn mesh(&self) -> Mesh {
        const WIDE: f32 = 0.155;
        let mut parts = Parts::default();
        let long = self.long();
        let here = Transform::default();
        let up = |t: f32| self.rise(t) - self.from.y;
        for i in 0..(long / WIDE) as u32 {
            let t = (i as f32 + 0.5) * WIDE;
            // No two are cut alike.
            let odd = (i as f32 * 12.99).sin() * 43.7;
            let odd = odd - odd.floor();
            let lean = (up(t + 0.05) - up(t - 0.05)) / 0.1;
            let plank = Transform::from_xyz(0.03 * (odd - 0.5), up(t), -t)
                .with_rotation(Quat::from_rotation_x(lean.atan()));
            let half = Vec3::new(HALF + 0.05 * odd, 0.0, WIDE * 0.5 - 0.009);
            let colour = PLANKS[(odd * 2.99) as usize];
            parts.block(plank, -half - Vec3::Y * 0.045, half, colour);
        }
        for x in [-HALF + 0.12, HALF - 0.12] {
            // The beams under them.
            let (a, b) = (
                Vec3::new(x - 0.05, 0.0, -long + 0.05),
                Vec3::new(x + 0.05, 0.0, -RISES),
            );
            let top = Vec3::Y * (self.to.y - self.from.y - 0.05);
            parts.block(here, a + top - Vec3::Y * 0.13, b + top, POST);
        }
        let posts = (long / 2.4).ceil() as u32;
        for i in 1..=posts {
            let t = RISES * 0.8 + (long - 0.12 - RISES * 0.8) * i as f32 / posts as f32;
            for side in [-1.0, 1.0] {
                let at = Vec3::new(side * (HALF + 0.05), up(t), -t);
                let tall = if i < posts { 0.12 } else { 0.55 };
                let half = Vec3::new(0.06, 0.0, 0.06);
                parts.block(
                    here,
                    at - half - Vec3::Y * 1.6,
                    at + half + Vec3::Y * tall,
                    POST,
                );
            }
        }
        self.lantern(&mut parts);
        parts.mesh()
    }

    /// A tall post, and what holds the glass.
    fn lantern(&self, parts: &mut Parts) {
        let (here, lamp) = (Transform::default(), self.lamp());
        let half = Vec3::new(0.045, 0.0, 0.045);
        parts.block(
            here,
            lamp - half - Vec3::Y * 1.0,
            lamp + half - Vec3::Y * 0.13,
            POST,
        );
        let plate = Vec3::new(0.095, 0.012, 0.095);
        for y in [-0.125, 0.125] {
            let at = lamp + Vec3::Y * y;
            parts.block(here, at - plate, at + plate, IRON);
        }
        let cap = lamp + Vec3::Y * 0.16;
        parts.block(
            here,
            cap - plate * 0.55,
            cap + plate * 0.55 + Vec3::Y * 0.02,
            IRON,
        );
        for (x, z) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
            let at = lamp + Vec3::new(x, 0.0, z) * 0.08;
            let half = Vec3::new(0.008, 0.125, 0.008);
            parts.block(here, at - half, at + half, IRON);
        }
    }

    fn glass(&self) -> Mesh {
        let mut parts = Parts::default();
        let half = Vec3::new(0.06, 0.10, 0.06);
        parts.block(
            Transform::default(),
            self.lamp() - half,
            self.lamp() + half,
            [1.0; 3],
        );
        parts.mesh()
    }
}

#[derive(Default)]
pub struct Built {
    skins: Option<[Handle<StandardMaterial>; 2]>,
    there: Option<(Vec3, Entity)>,
}

/// Puts up the one of the mile you're in, and takes the last one down.
pub fn build(
    mut commands: Commands,
    boat: Res<Boat>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut built: Local<Built>,
) {
    if built.there.map(|(from, _)| from) == boat.jetty.map(|jetty| jetty.from) {
        return;
    }
    if let Some((_, old)) = built.there.take() {
        commands.entity(old).despawn();
    }
    let Some(jetty) = boat.jetty else { return };
    let [wood, glass] = built.skins.get_or_insert_with(|| {
        let wood = StandardMaterial {
            perceptual_roughness: 0.9,
            reflectance: 0.25,
            cull_mode: None,
            double_sided: true,
            ..default()
        };
        let glass = StandardMaterial {
            emissive: LinearRgba::rgb(1.0, 0.50, 0.15) * 9.0,
            ..wood.clone()
        };
        [materials.add(wood), materials.add(glass)]
    });
    let entity = commands
        .spawn((
            Mesh3d(meshes.add(jetty.mesh())),
            MeshMaterial3d(wood.clone()),
            jetty.place(),
        ))
        .with_child((
            Mesh3d(meshes.add(jetty.glass())),
            MeshMaterial3d(glass.clone()),
        ))
        .id();
    built.there = Some((jetty.from, entity));
}
