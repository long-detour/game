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
use road::{Road, Way};

const BROWN: [f32; 3] = [0.105, 0.034, 0.010];
/// As fine as half a mile's sheet.
const FINE: usize = SHEET / 2;
/// Where the two faces are, in the whole sheet's pixels.
const EARLY: (Point, Point) = ((0.0, 0.0), (1024.0, 600.0));
const POINTER: (Point, Point) = ((0.0, 640.0), (1024.0, 896.0));
/// How long before the side road the first stands, as it says, and how far past its middle the other.
const BEFORE: f32 = 200.0;
const ACROSS: f32 = 6.0;
/// Metres right of the long road's middle.
const ASIDE: f32 = 6.6;

/// Both of them. The miles come again, and the signs with them.
#[derive(Component)]
pub struct Turnoff;

/// Where the signs stand in the first round of the miles: each with its face to whoever comes.
fn places(road: &Road) -> [Transform; 2] {
    let mouth = road.on(Way::Side, 0.0).pos;
    let leaves = road.nearest(mouth.x, mouth.z).0;
    [leaves - BEFORE, leaves + ACROSS].map(|s| {
        let way = road.at(s).fwd.with_y(0.0);
        Transform::from_translation(road.beside(s, ASIDE)).looking_to(way, Vec3::Y)
    })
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
    plate.text("RACE TRACK", 256.0, 46.0, 68.0, WHITE);
    arrow(&mut plate, (70.0, 208.0), 150.0);
    plate.text("200 M", 360.0, 176.0, 64.0, WHITE);
    arrow(&mut plate, (26.0, 384.0), 86.0);
    plate.text("RACE TRACK", 312.0, 356.0, 56.0, WHITE);
    plate
}

/// A board of this half size on two posts, its middle so high.
fn board(
    (solid, faces): (&mut Parts, &mut Parts),
    place: Transform,
    (half, high): (Vec2, f32),
    face: (Point, Point),
) {
    for x in [-0.7, 0.7] {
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
    let [early, pointer] = places(&road.0);
    // Around the first, as positions are exact only near zero.
    let at = early.translation;
    let from_there = |place: Transform| place.with_translation(place.translation - at);
    let both = (&mut solid, &mut faces);
    board(both, from_there(early), (Vec2::new(1.4, 0.82), 1.95), EARLY);
    let both = (&mut solid, &mut faces);
    board(
        both,
        from_there(pointer),
        (Vec2::new(1.3, 0.325), 1.35),
        POINTER,
    );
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

    /// Beside the asphalt, before the side road and behind it, and turned to whoever comes.
    #[test]
    fn they_stand_where_it_leaves() {
        let world = Road::world();
        let mouth = world.on(Way::Side, 0.0).pos;
        let leaves = world.nearest(mouth.x, mouth.z).0;
        let [early, pointer] = places(&world).map(|place| {
            let p = place.translation;
            let (s, lateral) = world.nearest(p.x, p.z);
            assert!((lateral - ASIDE).abs() < 0.1, "{lateral}");
            assert!(place.back().dot(world.at(s).fwd) < -0.9);
            s - leaves
        });
        assert!((early + BEFORE).abs() < 1.0 && (pointer - ACROSS).abs() < 1.0);
    }
}
