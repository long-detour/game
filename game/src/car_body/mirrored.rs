//! Your car for the lake and the wet road to mirror: a coarser copy that only the mirror's camera
//! sees. It's drawn there at a third of the picture's width, where the car's 135,000 triangles were
//! mostly smaller than a pixel. Once anything is bent, open or gone, the mirror shows the car itself.

use super::{
    WheelOf,
    coupe::{BUMPERS, Shapes},
    hazard::blinker,
    paint::Paints,
    parts::Material,
    shape::Shape,
};
use crate::{
    dents::{Lamp, Metal, Panels},
    drive::Drive,
    look::{GlassMaterial, MirrorCamera, ONLY_MIRRORED, YOURS, leaves_out},
};
use bevy::{camera::visibility::RenderLayers, light::NotShadowCaster, prelude::*};
use std::f32::consts::PI;

/// Corners closer together become one, metres. That's four pixels in the mirror, from behind the car,
/// and a third of the car's triangles: what's moved by it is less than a ripple moves.
const COARSE: f32 = 0.05;

type Piece = (Handle<Mesh>, Material);

pub struct Mirrored {
    /// And where it stands.
    body: Vec<(Piece, Vec3)>,
    lens: Piece,
    amber: Piece,
    glass: (Handle<Mesh>, Handle<GlassMaterial>),
    /// Tyre and rim, front and rear.
    wheels: [[Piece; 2]; 2],
}

impl Mirrored {
    pub fn new(
        shapes: &Shapes,
        wheel: &(Shape, Shape),
        rear: Option<&(Shape, Shape)>,
        paints: &Paints,
        meshes: &mut Assets<Mesh>,
    ) -> Self {
        let mut piece = |shape: &Shape, material: &Material| {
            (meshes.add(shape.coarser(COARSE).mesh()), material.clone())
        };
        let [paint, dull] = &paints.yours;
        let chrome = &paints.chrome;
        let [front, back] = &shapes.bumpers;
        // No car has all of them.
        let body = [
            (&shapes.paint, paint, Vec3::ZERO),
            (&shapes.chrome, chrome, Vec3::ZERO),
            (&shapes.dull(), dull, Vec3::ZERO),
            (&shapes.cream, &paints.cream, Vec3::ZERO),
            (front, chrome, BUMPERS[0]),
            (back, chrome, BUMPERS[1]),
        ]
        .into_iter()
        .filter(|(shape, ..)| !shape.positions.is_empty())
        .map(|(shape, material, at)| (piece(shape, material), at))
        .collect();
        let wheels = [wheel, rear.unwrap_or(wheel)]
            .map(|(tyre, rim)| [piece(tyre, dull), piece(rim, chrome)]);
        let (lens, amber) = (
            piece(&shapes.lens, &paints.your_lens),
            piece(&shapes.amber, &paints.amber),
        );
        // The rear window on the left is a part of its own only in the car itself.
        let mut glass = shapes.glass.clone();
        glass.join(&shapes.quarter);
        Self {
            body,
            lens,
            amber,
            glass: (
                meshes.add(glass.coarser(COARSE).mesh()),
                paints.glass.clone(),
            ),
            wheels,
        }
    }

    pub fn hang(&self, car: &mut ChildSpawnerCommands) {
        let only = || (RenderLayers::layer(ONLY_MIRRORED), NotShadowCaster);
        for ((mesh, material), at) in &self.body {
            car.spawn((
                Metal,
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(*at),
                only(),
            ));
        }
        let (mesh, material) = self.lens.clone();
        car.spawn((Lamp, Metal, Mesh3d(mesh), MeshMaterial3d(material), only()));
        let (mesh, material) = self.glass.clone();
        car.spawn((Metal, Mesh3d(mesh), MeshMaterial3d(material), only()));
        car.spawn(blinker(&self.amber.0, &self.amber.1))
            .insert(RenderLayers::layer(ONLY_MIRRORED));
        for i in 0..4 {
            // As in `Set::wheel`.
            let turn = if i % 2 == 0 { PI } else { 0.0 };
            car.spawn((WheelOf(i), Transform::default(), Visibility::default()))
                .with_children(|wheel| {
                    for (mesh, material) in &self.wheels[i / 2] {
                        wheel.spawn((
                            Mesh3d(mesh.clone()),
                            MeshMaterial3d(material.clone()),
                            Transform::from_rotation(Quat::from_rotation_y(turn)),
                            only(),
                        ));
                    }
                });
        }
    }
}

/// On what the car and its copy share: tail lamps.
pub fn both() -> RenderLayers {
    RenderLayers::from_layers(&[YOURS, ONLY_MIRRORED])
}

/// Whether the mirror sees the copy, or the car itself.
pub fn choose(
    (drive, panels): (Res<Drive>, Res<Panels>),
    mut mirror: Query<&mut RenderLayers, With<MirrorCamera>>,
    mut never: Local<Option<bool>>,
) {
    // To compare the two.
    let never = *never.get_or_insert_with(|| leaves_out("wholecar"));
    let whole = !never && drive.wreck.taken == 0.0 && !panels.any_apart();
    let (sees, misses) = if whole {
        (ONLY_MIRRORED, YOURS)
    } else {
        (YOURS, ONLY_MIRRORED)
    };
    for mut layers in &mut mirror {
        let wanted = layers.clone().with(sees).without(misses);
        layers.set_if_neq(wanted);
    }
}
