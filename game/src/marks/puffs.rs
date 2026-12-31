//! Smoke, dust and spray: soft balls that the wheels throw up.

use crate::{camera::MainCamera, drive::Drive, world::TheRoad};
use bevy::prelude::*;
use car::Wheel;
use road::Surface;

pub const PUFFS: usize = 90;

#[derive(Component)]
pub struct PuffMesh;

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
pub struct Puffs {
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

impl Puffs {
    pub fn any(&self) -> bool {
        self.all.iter().any(|puff| puff.age < 1.0)
    }

    fn add(&mut self, dirt: &Dirt, wheel: &Wheel, vel: Vec3) {
        let jitter = Vec3::new(self.random(), self.random() * 0.3, self.random());
        self.all[self.next] = Puff {
            at: wheel.contact + Vec3::Y * 0.15 + jitter * 0.3,
            going: vel * 0.25 + jitter * 1.6 + Vec3::Y * 0.7,
            colour: dirt.colour,
            strength: dirt.strength,
            age: 0.0,
            life: dirt.life * (1.0 + self.random() * 0.5),
            grows: dirt.grows,
        };
        self.next = (self.next + 1) % PUFFS;
    }

    /// -0.5 to 0.5.
    fn random(&mut self) -> f32 {
        self.seed = self
            .seed
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        (self.seed >> 16) as f32 / 65_535.0 - 0.5
    }
}

/// What a wheel throws up where it is.
struct Dirt {
    /// Puffs a second.
    rate: f32,
    colour: Vec3,
    strength: f32,
    life: f32,
    grows: f32,
}

impl Dirt {
    /// Of a wheel that `skid`s at this `speed`. `wet` and `deep`: rain and puddles, 0 to 1.
    fn new(surface: Surface, skid: f32, speed: f32, wet: f32, deep: f32) -> Self {
        let (rate, colour, strength, life) = match surface {
            Surface::Asphalt if wet > 0.1 => (
                (speed - 6.0) * (0.6 * wet + 1.0 * deep),
                Vec3::new(0.62, 0.66, 0.72),
                0.42 + 0.4 * deep,
                0.5,
            ),
            Surface::Asphalt => ((skid - 3.0) * 5.0, Vec3::new(0.75, 0.73, 0.72), 0.22, 1.3),
            Surface::Gravel => (
                (speed - 4.0) * 1.2 + skid * 3.0,
                Vec3::new(0.55, 0.45, 0.34),
                0.30,
                1.6,
            ),
            Surface::Grass => (skid * 2.5, Vec3::new(0.40, 0.34, 0.24), 0.22, 0.9),
        };
        // Spray stays small: big soft balls right behind the car cover the picture many times over.
        let grows = if surface == Surface::Asphalt && wet > 0.1 {
            0.5 + 0.3 * deep
        } else {
            1.5
        };
        Self {
            rate,
            colour,
            strength,
            life,
            grows,
        }
    }
}

pub fn throw(
    drive: Res<Drive>,
    road: Res<TheRoad>,
    time: Res<Time>,
    mut puffs: ResMut<Puffs>,
    mut without: Local<Option<bool>>,
) {
    let dt = time.delta_secs().min(0.1);
    let car = &drive.car;
    // Off a wet road the wheels throw up spray.
    let wet = if *without.get_or_insert_with(|| crate::look::leaves_out("nospray")) {
        0.0
    } else {
        road.0.storm(drive.s)
    };
    for (i, wheel) in car.wheels.iter().enumerate() {
        if wheel.load < 100.0 {
            continue;
        }
        let ground = road.0.ground(wheel.contact.x, wheel.contact.z);
        let deep = wet * (road.0.puddle(ground.s, ground.lateral) * 3.0).min(1.0);
        let dirt = Dirt::new(ground.surface, wheel.skid, car.vel.length(), wet, deep);
        puffs.due[i] += dirt.rate.clamp(0.0, 30.0) * dt;
        while puffs.due[i] >= 1.0 {
            puffs.due[i] -= 1.0;
            puffs.add(&dirt, wheel, car.vel);
        }
    }
}

/// Moves them on and draws them.
pub fn show(
    time: Res<Time>,
    camera: Single<&Transform, With<MainCamera>>,
    mut puffs: ResMut<Puffs>,
    drawn: Single<(&Mesh3d, &mut Visibility), With<PuffMesh>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut shown: Local<bool>,
) {
    let dt = time.delta_secs().min(0.1);
    let (mesh, mut visible) = drawn.into_inner();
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
