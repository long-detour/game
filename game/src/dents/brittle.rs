//! The race car's nose is of carbon, which doesn't crumple: it breaks. In up to three pieces, left,
//! middle and right, cut from its own body when the game starts, so that they have its paint and its
//! numbers. What stays on the car ends in a jagged edge: see `snapped_at` in `look/bent.wesl`, which has
//! the same numbers.

use super::{
    Battered, Part, Skin, bent_tag,
    bumpers::{AllCars, Leaving, Loose},
};
use crate::{car_body::racer, look::CarMaterial, replay::Tape};
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, VertexAttributeValues},
    prelude::*,
};
use wreck::Wreck;

/// A piece goes once the metal behind it has moved this far, metres.
const SNAPS: f32 = 0.30;
/// Half as wide as the middle piece.
const HALF: f32 = 0.33;

/// Which pieces of this nose are off: left, middle, right.
pub fn snapped(wreck: &Wreck) -> [bool; 3] {
    [-0.6, 0.0, 0.6].map(|x| wreck.folded_at(Vec3::new(x, 0.42, Wreck::LOW.z)).length() > SNAPS)
}

/// How far back the edge is, and which piece a place ahead of it belongs to.
fn piece(at: Vec3) -> Option<usize> {
    let zigzag = |v: f32| (v.rem_euclid(1.0) - 0.5).abs() * 2.0;
    let edge =
        -1.66 + 0.10 * zigzag(at.x * 3.1 + at.y * 1.7) + 0.05 * zigzag(at.x * 8.3 - at.y * 6.1);
    let side = 1 + usize::from(at.x > HALF) - usize::from(at.x < -HALF);
    (at.z < edge).then_some(side)
}

#[derive(Default)]
struct Piece {
    looks: Vec<(Handle<Mesh>, Handle<CarMaterial>)>,
    low: Vec3,
    high: Vec3,
}

impl Piece {
    fn new() -> Self {
        Self {
            looks: Vec::new(),
            low: Vec3::INFINITY,
            high: Vec3::NEG_INFINITY,
        }
    }
}

#[derive(Resource, Default)]
pub struct Pieces([Piece; 3]);

/// Cuts them out. Other cars have none.
pub fn cut(
    mut pieces: ResMut<Pieces>,
    mut meshes: ResMut<Assets<Mesh>>,
    body: Query<(&Skin, &Mesh3d, &MeshMaterial3d<CarMaterial>)>,
) {
    if !racer() {
        return;
    }
    for (which, piece) in pieces.0.iter_mut().enumerate() {
        *piece = Piece::new();
        for (_, mesh, material) in &body {
            let Some(part) = meshes
                .get(&mesh.0)
                .and_then(|mesh| only(mesh, which, piece))
            else {
                continue;
            };
            piece.looks.push((meshes.add(part), material.0.clone()));
        }
    }
}

/// The triangles of `mesh` that belong to piece `which`.
fn only(mesh: &Mesh, which: usize, piece_of: &mut Piece) -> Option<Mesh> {
    let Some(VertexAttributeValues::Float32x3(at)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        return None;
    };
    let indices: Vec<usize> = mesh.indices()?.iter().collect();
    let (mut kept, mut new) = (Vec::new(), vec![u32::MAX; at.len()]);
    let mut out = Vec::new();
    for corners in indices.as_chunks::<3>().0 {
        let middle = corners.map(|i| Vec3::from(at[i])).iter().sum::<Vec3>() / 3.0;
        if piece(middle) != Some(which) {
            continue;
        }
        for &i in corners {
            if new[i] == u32::MAX {
                new[i] = kept.len() as u32;
                kept.push(i);
                piece_of.low = piece_of.low.min(Vec3::from(at[i]));
                piece_of.high = piece_of.high.max(Vec3::from(at[i]));
            }
            out.push(new[i]);
        }
    }
    if out.is_empty() {
        return None;
    }
    let mut part = Mesh::new(mesh.primitive_topology(), RenderAssetUsages::RENDER_WORLD);
    for (attribute, values) in mesh.attributes() {
        part.insert_attribute(*attribute, some(values, &kept)?);
    }
    part.insert_indices(Indices::U32(out));
    Some(part)
}

/// These corners' numbers only.
fn some(values: &VertexAttributeValues, kept: &[usize]) -> Option<VertexAttributeValues> {
    use VertexAttributeValues::{Float32x2, Float32x3, Float32x4};
    Some(match values {
        Float32x2(all) => Float32x2(kept.iter().map(|&i| all[i]).collect()),
        Float32x3(all) => Float32x3(kept.iter().map(|&i| all[i]).collect()),
        Float32x4(all) => Float32x4(kept.iter().map(|&i| all[i]).collect()),
        _ => return None,
    })
}

/// Lets go of what has just broken.
pub fn snap(
    mut leaving: Leaving,
    (all, pieces, tape): (AllCars, Res<Pieces>, Res<Tape>),
    mut cars: Query<(&mut Battered, &Transform)>,
) {
    if pieces.0[1].looks.is_empty() {
        return;
    }
    for (mut hurt, pose) in cars.iter_mut().filter(|(hurt, _)| hurt.who.is_none()) {
        let (car, wreck) = all.car(None);
        let now = if wreck.version() == 0 {
            [false; 3]
        } else {
            snapped(wreck)
        };
        // Once off, it stays off until the car is whole again, which starts a new `Battered`.
        for which in 0..3 {
            if !now[which] || hurt.snapped[which] {
                continue;
            }
            hurt.snapped[which] = true;
            let piece = &pieces.0[which];
            if tape.rewound || piece.looks.is_empty() {
                continue;
            }
            let (middle, half) = (
                (piece.low + piece.high) / 2.0,
                (piece.high - piece.low) / 2.0,
            );
            let at = *pose * Transform::from_translation(middle);
            let out = Vec3::new(which as f32 - 1.0, 0.7, -0.6);
            let corners = [
                Vec3::new(-half.x, 0.0, -half.z),
                Vec3::new(half.x, 0.0, -half.z),
                Vec3::new(-half.x, 0.0, half.z),
                Vec3::new(half.x, 0.0, half.z),
                Vec3::Y * half.y,
            ];
            let loose = Loose::panel(car, at.translation, out, corners);
            leaving.lay(wreck, |commands, slot| {
                let mut whole = commands.spawn((loose, at, Visibility::default()));
                whole.with_children(|whole| {
                    for (mesh, material) in &piece.looks {
                        whole.spawn((
                            Mesh3d(mesh.clone()),
                            MeshMaterial3d(material.clone()),
                            Transform::from_translation(-middle),
                            bent_tag(slot, Part::Body, false),
                        ));
                    }
                });
                whole.id()
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{drive::Drive, world::TheRoad};
    use car::STEP;
    use robot::crash::Kind;

    #[test]
    fn a_tree_breaks_the_nose_and_a_bush_doesnt() {
        let road = TheRoad::default();
        for (kind, breaks) in [
            (Kind::Tree, true),
            (Kind::Bush, false),
            (Kind::Cones, false),
        ] {
            let (mut drive, mut others) = Drive::before_crash(kind, 300.0, &road).expect("a place");
            for _ in 0..(5.0 / STEP) as usize {
                drive.decide(&others, &road);
                drive.step(&mut others, &road);
            }
            assert_eq!(snapped(&drive.wreck).contains(&true), breaks, "{kind:?}");
        }
    }

    #[test]
    fn each_triangle_goes_to_one_piece_or_stays() {
        let mut plate = Mesh::from(
            Plane3d::new(Vec3::Y, Vec2::new(0.9, 2.1))
                .mesh()
                .subdivisions(40),
        );
        plate.remove_attribute(Mesh::ATTRIBUTE_TANGENT);
        let all = plate.indices().unwrap().len();
        let mut piece = Piece::new();
        let cut = [0, 1, 2].map(|i| {
            only(&plate, i, &mut piece)
                .unwrap()
                .indices()
                .unwrap()
                .len()
        });
        println!("{cut:?} of {all}");
        assert!(cut.iter().all(|n| *n > 0) && cut.iter().sum::<usize>() < all / 4);
        assert!(piece.high.z < -1.3 && piece.low.z <= -2.0);
    }
}
