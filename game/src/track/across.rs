//! The stand across the far end of the start straight, which looks back along it. It's set down straight:
//! one that followed the tight bend there would be stretched to twice its width.

use super::{
    light::Cuts,
    pieces::{BAY, CONCRETE},
    place::What,
    shape::Shape,
    stand,
    surface::Stuff,
};
use bevy::math::{Vec3, vec3};
use road::Road;

/// Counted from this far along: ahead to its front, and the first bay to the right.
const FROM: f32 = 340.0;
const AHEAD: f32 = 98.0;
const FIRST: f32 = -66.0;
pub const BAYS: u32 = 10;
const ROWS: u32 = 7;
/// How much lower than the straight it stands, as the land falls there, and how deep its foot goes.
const LOWER: f32 = 2.4;
const FOOT: f32 = 3.5;

/// Whether nothing else may stand behind the rail there.
pub fn takes(s: f32, side: f32) -> bool {
    side < 0.0 && (375.0..430.0).contains(&s)
}

/// The ways ahead and to the right, level, and the place it's counted from.
fn lies(road: &Road) -> (Vec3, Vec3, Vec3) {
    let frame = road.at(FROM);
    let level = |v: Vec3| Vec3::new(v.x, 0.0, v.z).normalize();
    let (ahead, right) = (level(frame.fwd), level(frame.right));
    (ahead, right, frame.pos + ahead * AHEAD - Vec3::Y * LOWER)
}

pub fn origin(road: &Road) -> Vec3 {
    lies(road).2
}

/// Puts one of its `BAYS` to the others.
pub fn bay(all: &mut Shape, road: &Road, bay: u32, cuts: &mut Cuts) {
    let (ahead, right, _) = lies(road);
    let mut piece = stand::stand(ROWS, [3.2, 3.2, 3.2], bay + 200);
    let deep = stand::last(ROWS).0 + 5.0;
    piece
        .of(Stuff::Concrete)
        .block(vec3(0.0, -FOOT, 0.0), vec3(deep, 0.0, BAY), CONCRETE);
    let along = FIRST + bay as f32 * BAY;
    all.stand(&piece, along, -1.0, |z| [right * (along + z), ahead, right]);
    let cut = cuts.of([(What::Stand(ROWS), 0.0)].into_iter());
    let places = piece.places.iter().zip(&piece.normals);
    all.opens
        .extend(places.map(|(at, normal)| cut.open(at.truncate(), *normal)));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// It stands behind the rails of both parts of the lap it's between, and its seats look this way.
    #[test]
    fn it_fits_between_the_rails() {
        let road = Road::track();
        let lap = road.lap().unwrap();
        let (origin, mut shape) = (origin(&road), Shape::default());
        for i in 0..BAYS {
            bay(&mut shape, &road, i, &mut Cuts::default());
        }
        for at in shape.places.iter().filter(|at| at.y > 0.0) {
            let p = *at + origin;
            let (s, lateral) = road.nearest(p.x, p.z);
            let rail = lap.barrier(s, lateral.signum()).map_or(0.0, f32::abs);
            // Its roof hangs out over the rail, higher than any car.
            assert!(
                at.y > 6.0 || lateral.abs() > rail + 0.6,
                "{at} is at {s}, {lateral}, the rail at {rail}"
            );
        }
        println!("{} triangles", shape.triangles());
    }
}
