//! The visitors' cars in the yard behind the stand: the simple shapes of the others' cars on the road.
//! They share those meshes, and the card draws equal ones at once. From afar each is a simpler one: there are
//! about a hundred, and on the side road they'd be two in five of all triangles.

use crate::{
    car_body::{Parts, kind},
    look::NOT_MIRRORED,
};
use bevy::{
    camera::visibility::{RenderLayers, VisibilityRange},
    prelude::*,
};
use road::{
    Road,
    lap::yard::{Parked, parked},
};

/// Where one stands on the ground.
fn stands(road: &Road, car: &Parked) -> Transform {
    let frame = road.at(car.s);
    let right = Vec3::new(frame.right.x, 0.0, frame.right.z).normalize();
    let mut at = frame.pos - right * car.left;
    at.y = road.height(at.x, at.z) + 0.03;
    let along = Transform::from_translation(at).looking_to(frame.fwd.with_y(0.0), Vec3::Y);
    along.with_rotation(along.rotation * Quat::from_rotation_y(car.turn))
}

/// About where they all are.
pub fn middle(road: &Road) -> Vec3 {
    let (mut sum, mut many) = (Vec3::ZERO, 0.0);
    for car in parked() {
        sum += stands(road, &car).translation;
        many += 1.0;
    }
    sum / many
}

/// From so many metres on the simpler one is there: its corners are then two pixels apart.
const FAR: f32 = 120.0;

/// What they're made of, besides the meshes of the others' cars.
pub struct Look {
    paint: Handle<StandardMaterial>,
    /// Coupes and campers, in each paint: made when they're first needed.
    far: Option<[Vec<Handle<Mesh>>; 2]>,
}

impl Look {
    pub fn new(plain: &mut Assets<StandardMaterial>) -> Self {
        Self {
            paint: plain.add(StandardMaterial {
                perceptual_roughness: 0.3,
                ..default()
            }),
            far: None,
        }
    }
}

pub fn park(
    commands: &mut Commands,
    road: &Road,
    parts: &Parts,
    Look { paint, far }: &mut Look,
    lies: Transform,
    meshes: &mut Assets<Mesh>,
) -> Vec<Entity> {
    let far = far.get_or_insert_with(|| {
        let each = parts.empty.each_ref();
        each.map(|car| car.in_each_paint(meshes))
    });
    let each = parked().flat_map(|car| {
        let far = &far[kind(car.looks)];
        let at = lies * stands(road, &car);
        [
            (parts.whole(car.looks), 0.0, FAR),
            (&far[car.looks as usize % far.len()], FAR, f32::INFINITY),
        ]
        .map(|(mesh, from, to)| {
            let car = commands.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(paint.clone()),
                VisibilityRange::abrupt(from, to),
                at,
                RenderLayers::layer(NOT_MIRRORED),
            ));
            car.id()
        })
    });
    each.collect()
}
