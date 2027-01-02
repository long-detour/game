//! Two brown signs where the side road to the race track leaves, if this world has one: one well
//! before it, and a pointer across from its mouth.

use super::{
    parts::Parts,
    sheet::SHEET,
    sheeting,
    things::{STEEL, WHITE, WOOD},
};
use crate::{
    drive::Drive,
    lettering::{Plate, Point},
    world::TheRoad,
};
use bevy::prelude::*;
use road::side::signs::{POSTS, Sign, signs};

const BROWN: [f32; 3] = [0.150, 0.050, 0.014];
const WORDS: &str = "RACE TRACK";
/// The middle and the size of the words on each, in the plate's own pixels.
const ON_EARLY: (f32, f32) = (256.0, 58.0);
const ON_POINTER: (f32, f32) = (306.0, 45.0);
/// As fine as half a mile's sheet.
const FINE: usize = SHEET / 2;
/// Where the two faces are, in the whole sheet's pixels.
const EARLY: (Point, Point) = ((0.0, 0.0), (1024.0, 600.0));
const POINTER: (Point, Point) = ((0.0, 640.0), (1024.0, 896.0));
/// Both of them. The miles come again, and the signs with them.
#[derive(Component)]
pub struct Turnoff;

/// Where one stands, with its face to whoever comes.
fn stands(sign: &Sign) -> Transform {
    Transform::from_translation(sign.foot).looking_to(sign.way, Vec3::Y)
}

/// An arrow to the left, its point at `x`, `y`, so many pixels long.
fn arrow(plate: &mut Plate, (x, y): Point, long: f32) {
    let (wide, thick) = (long * 0.34, long * 0.2);
    plate.line(&[(x + wide * 0.8, y), (x + long, y)], thick, WHITE);
    plate.fill(&[(x, y), (x + wide, y - wide), (x + wide, y + wide)], WHITE);
}

fn draw() -> Plate {
    let mut plate = Plate::new(FINE, FINE);
    for ((_, top), (_, bottom)) in [EARLY, POINTER] {
        let (top, bottom, right) = (top / 2.0, bottom / 2.0, FINE as f32);
        plate.round_box((0.0, top), (right, bottom), 1.0, WHITE);
        plate.round_box((6.0, top + 6.0), (right - 6.0, bottom - 6.0), 16.0, BROWN);
    }
    plate.text(WORDS, ON_EARLY.0, 50.0, ON_EARLY.1, WHITE);
    arrow(&mut plate, (70.0, 208.0), 150.0);
    plate.text("200 M", 360.0, 176.0, 64.0, WHITE);
    arrow(&mut plate, (26.0, 384.0), 86.0);
    plate.text(WORDS, ON_POINTER.0, 361.0, ON_POINTER.1, WHITE);
    plate
}

/// A board of this half size on two posts, its middle so high.
fn board(
    (solid, faces): (&mut Parts, &mut Parts),
    place: Transform,
    Sign { half, high, .. }: Sign,
    face: (Point, Point),
) {
    for x in [-POSTS, POSTS] {
        let (from, to) = (
            Vec3::new(x * half.x - 0.05, -0.6, -0.11),
            Vec3::new(x * half.x + 0.05, high + half.y - 0.06, -0.01),
        );
        solid.block(place, from, to, WOOD);
    }
    let place = place * Transform::from_xyz(0.0, high, 0.0);
    solid.block(place, (-half).extend(-0.005), half.extend(0.015), STEEL);
    faces.face(place, half, 0.019, face);
}

pub fn put_up(
    mut commands: Commands,
    road: Res<TheRoad>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if road.0.side_length().is_none() {
        return;
    }
    let (mut solid, mut faces) = (Parts::default(), Parts::default());
    let [early, pointer] = signs(&road.0);
    // Around the first, as positions are exact only near zero.
    let at = early.foot;
    let from_there = |sign: &Sign| stands(sign).with_translation(sign.foot - at);
    let both = (&mut solid, &mut faces);
    board(both, from_there(&early), early, EARLY);
    let both = (&mut solid, &mut faces);
    board(both, from_there(&pointer), pointer, POINTER);
    let (bytes, levels) = draw().into_mips();
    let faces_look = sheeting(images.add(super::picture(bytes, levels, FINE)));
    commands
        .spawn((
            Turnoff,
            Name::new("Signs to the race track"),
            Transform::from_translation(at),
            Visibility::default(),
        ))
        .with_children(|here| {
            here.spawn((
                Mesh3d(meshes.add(solid.mesh())),
                MeshMaterial3d(materials.add(super::solid_look())),
            ));
            here.spawn((
                Mesh3d(meshes.add(faces.mesh())),
                MeshMaterial3d(materials.add(faces_look)),
            ));
        });
}

/// Keeps them in the round of the miles you're in, or just before.
pub fn come_again(
    (drive, road): (Res<Drive>, Res<TheRoad>),
    mut signs: Query<&mut Transform, With<Turnoff>>,
    mut last: Local<i64>,
) {
    let many = road.0.len() as i64;
    let round = road.0.index_at(drive.s).div_euclid(many);
    if round == *last {
        return;
    }
    let from = |round: i64| road.0.placed(round * many).origin;
    for mut at in &mut signs {
        at.translation += from(round) - from(*last);
    }
    *last = round;
}

#[cfg(test)]
mod tests {
    use super::*;
    use road::Road;

    /// With some brown to its left and right, and behind the pointer's arrow.
    #[test]
    fn the_words_fit() {
        for ((middle, size), from) in [(ON_EARLY, 30.0), (ON_POINTER, 124.0)] {
            let half = crate::lettering::text_width(WORDS) * size / 2.0;
            let (left, right) = (middle - half, middle + half);
            assert!(
                left > from && right < FINE as f32 - 30.0,
                "{left} to {right}"
            );
        }
    }

    #[test]
    fn their_faces_look_at_whoever_comes() {
        let world = Road::world();
        for sign in signs(&world) {
            let (s, _) = world.nearest(sign.foot.x, sign.foot.z);
            assert!(stands(&sign).back().dot(world.at(s).fwd) < -0.9);
        }
    }
}
