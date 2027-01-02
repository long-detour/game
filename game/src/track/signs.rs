//! What one reads or is stopped by along the start straight: lamps on an arm, and cloths with colours.

use super::{
    pieces::{BAY, DARK, STEEL},
    shape::{Paint, Shape},
    surface::Stuff,
};
use bevy::math::{Vec3, vec3};

/// A mast beside the track, an arm from it half across, held by two ropes, and two rows of lamps on it:
/// the red ones are lit, the green ones nearly out.
pub fn arm() -> Shape {
    const HIGH: f32 = 7.4;
    const REACH: f32 = 15.0;
    let mut out = Shape::default();
    out.of(Stuff::Sheet);
    out.block(vec3(-0.3, 0.0, -0.3), vec3(0.4, HIGH + 2.8, 0.3), DARK);
    out.block(
        vec3(-REACH, HIGH - 0.2, -0.2),
        vec3(1.8, HIGH + 0.25, 0.2),
        DARK,
    );
    let top = vec3(0.0, HIGH + 2.6, 0.0);
    for end in [-REACH * 0.45, -REACH * 0.85] {
        out.beam(top, vec3(end, HIGH + 0.2, 0.0), 0.05, STEEL);
    }
    let (from, wide) = (-REACH * 0.8, 3.0);
    out.block(
        vec3(from, HIGH - 0.65, -0.3),
        vec3(from + wide, HIGH + 0.75, -0.2),
        DARK,
    );
    out.of(Stuff::Lamp);
    for i in 0..5 {
        let x = from + 0.14 + i as f32 * 0.58;
        for (y, paint) in [(0.1, [0.01, 0.1, 0.025]), (-0.55, [4.0, 0.25, 0.18])] {
            let low = vec3(x, HIGH + y, -0.31);
            let (right, up) = (Vec3::X * 0.42, Vec3::Y * 0.5);
            out.face([low, low + up, low + up + right, low + right], paint);
        }
    }
    out
}

/// Three cloths a bay on the fence, each with a lighter middle.
pub fn banners(number: u32) -> Shape {
    const CLOTHS: [[Paint; 2]; 2] = [
        [[0.03, 0.12, 0.42], [0.1, 0.4, 0.8]],
        [[0.6, 0.12, 0.03], [0.95, 0.4, 0.1]],
    ];
    let mut out = Shape::default();
    out.of(Stuff::Sheet);
    for i in 0..3 {
        let [edge, middle] = CLOTHS[(number * 3 + i) as usize % 2];
        let (z, wide) = (0.2 + i as f32 * BAY / 3.0, BAY / 3.0 - 0.3);
        out.block(vec3(0.02, 0.35, z), vec3(0.08, 2.2, z + wide), edge);
        let at = |y: f32, along: f32| vec3(0.01, y, z + wide * along);
        out.face(
            [at(0.7, 0.2), at(0.7, 0.8), at(1.85, 0.8), at(1.85, 0.2)],
            middle,
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whoever comes along the track sees the lamps, and a lorry fits under the arm.
    #[test]
    fn the_lamps_look_at_who_comes() {
        let out = arm();
        for ((at, normal), stuff) in out.places.iter().zip(&out.normals).zip(&out.stuffs) {
            assert!(*stuff != Stuff::Lamp || normal.z < -0.9, "{at} {normal}");
            assert!(at.x > -0.4 || at.y > 6.0, "{at}");
        }
    }
}
