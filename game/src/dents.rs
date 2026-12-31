//! Dents, and bumpers that come off. A knock pushes the metal in where it landed, on your car and
//! on the others. R puts you back on the road in a whole car.
//!
//! It costs nothing until something is hit, and then only once: the meshes are bent, not animated.

mod bumpers;
mod metal;

pub use self::bumpers::Bumper;
use self::{
    bumpers::{Fallen, hang, tumble},
    metal::{Dent, bend_mesh},
};
use crate::{
    drive::{Drive, DriveSet},
    sparks::Sparks,
    traffic::Others,
};
use bevy::prelude::*;
use car::Car;
use wreck::Wreck;

pub struct DentsPlugin;

impl Plugin for DentsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Fallen>()
            .add_systems(Update, (knocks, bend, hang, tumble).chain().after(DriveSet));
    }
}

/// On a car: what has happened to it.
#[derive(Component, Default)]
pub struct Battered {
    /// Which of the others; `None` is you.
    pub who: Option<usize>,
    /// Changes when it's another car, or a whole one again.
    life: u32,
    dents: Vec<Dent>,
    /// How far the front and the rear are folded, in metres, and at which version of the wreck.
    ends: [f32; 2],
    seen: u32,
    /// The side that was hit last, -1 left, 1 right: there a bumper lets go first.
    side: f32,
    dropped: [bool; 2],
    wait: f32,
    /// Where it scrapes, in the car's frame, and seconds until that's over.
    scrape: (Vec3, f32),
}

impl Battered {
    pub fn who(who: usize) -> Self {
        Self {
            who: Some(who),
            life: u32::MAX,
            ..default()
        }
    }

    /// Sparks from where it scrapes.
    fn sparks(&mut self, car: &Car, dt: f32, sparks: &mut Sparks) {
        if self.scrape.1 <= 0.0 {
            return;
        }
        self.scrape.1 -= dt;
        let (origin, turn) = car.model();
        let arm = turn * self.scrape.0;
        let going = car.vel + car.ang.cross(arm);
        if going.length() > 4.0 {
            let floor = car.wheels[0].contact.y;
            let count = (going.length() * 12.0).min(240.0) * dt;
            sparks.throw(origin + arm, going, floor, count);
        }
    }

    /// Takes the car's hardest knock and writes it down.
    fn strike(&mut self, car: &mut Car, dt: f32) {
        if self.wait > 0.0 {
            self.wait -= dt;
            return;
        }
        let Some(knock) = car.knock.take() else {
            return;
        };
        if knock.speed > 0.15 {
            self.scrape = (knock.at, 0.12);
        }
        if knock.speed < SCRATCH {
            return;
        }
        // Scraping along a rail is a dent every now and then, not one a frame.
        self.wait = 0.15;
        if self.dents.len() < MOST_DENTS {
            self.dents.push(Dent::new(&knock));
        }
        if knock.at.z.abs() > 1.2 {
            self.side = if knock.at.x < 0.0 { -1.0 } else { 1.0 };
        }
    }
}

/// On a part of a car that bends with it.
#[derive(Component)]
pub struct Metal {
    /// As it left the factory.
    whole: Handle<Mesh>,
    /// How many of the car's dents it has.
    done: usize,
}

impl Metal {
    pub fn new(whole: Handle<Mesh>) -> Self {
        Self { whole, done: 0 }
    }
}

/// Slower knocks than this leave nothing, m/s.
const SCRATCH: f32 = 2.0;
const MOST_DENTS: usize = 24;

/// What has happened to each car since the last frame.
fn knocks(
    time: Res<Time>,
    mut drive: ResMut<Drive>,
    mut others: ResMut<Others>,
    mut cars: Query<&mut Battered>,
    mut sparks: ResMut<Sparks>,
) {
    for mut hurt in &mut cars {
        let (car, wreck, life): (&mut Car, &Wreck, u32) = match hurt.who {
            None => {
                let drive = drive.bypass_change_detection();
                (&mut drive.car, &drive.wreck, drive.life)
            }
            Some(who) => {
                let traffic = &mut others.0;
                let other = &mut traffic.others[who];
                (&mut other.car, &traffic.wrecks[who], other.life)
            }
        };
        if hurt.life != life {
            car.knock = None;
            *hurt = Battered {
                who: hurt.who,
                life,
                ..default()
            };
            continue;
        }
        if hurt.seen != wreck.version() {
            hurt.seen = wreck.version();
            hurt.ends = [Wreck::LOW.z, Wreck::HIGH.z].map(|z| folded(wreck, z));
        }
        hurt.sparks(car, time.delta_secs(), &mut sparks);
        hurt.strike(car, time.delta_secs());
    }
}

/// How far this end of a car is folded, in metres: the most at its corners and its middle.
fn folded(wreck: &Wreck, z: f32) -> f32 {
    [-0.7, 0.0, 0.7]
        .map(|x| wreck.moved_at(Vec3::new(x, 0.45, z)).length())
        .into_iter()
        .fold(0.0, f32::max)
}

fn bend(
    cars: Query<(&Battered, &Children)>,
    mut metal: Query<(&mut Metal, &mut Mesh3d, Option<&Bumper>)>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    for (hurt, children) in &cars {
        for &child in children {
            let Ok((mut metal, mut shown, bumper)) = metal.get_mut(child) else {
                continue;
            };
            if metal.done > hurt.dents.len() {
                // A whole car again.
                metal.done = 0;
                shown.0 = metal.whole.clone();
            }
            if metal.done == hurt.dents.len() {
                continue;
            }
            let Some(whole) = meshes.get(&metal.whole).cloned() else {
                continue;
            };
            let mut mesh = meshes.get(&shown.0).unwrap_or(&whole).clone();
            let offset = bumper.map_or(Vec3::ZERO, |b| b.1);
            bend_mesh(&mut mesh, &whole, &hurt.dents[metal.done..], offset);
            shown.0 = meshes.add(mesh);
            metal.done = hurt.dents.len();
        }
    }
}
