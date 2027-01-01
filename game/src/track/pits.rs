//! The pits beside the start straight, a bay at a time: the garages, the lane before them, and the wall
//! with its screens.

use super::{
    pieces::{BAY, CONCRETE, DARK, SHADE, STEEL, WHITE},
    shape::{Paint, Shape, unit},
    surface::Stuff,
};
use bevy::math::{Vec3, vec3};

const GREY: Paint = [0.24, 0.245, 0.25];
/// The garages' upper floor: white, and the lamps right over it give it as much light again as the sky.
const PLASTER: Paint = [1.3, 1.31, 1.33];
/// And below it, where one sees it between the screens.
const WALL: Paint = [1.0, 1.0, 1.0];

/// How deep and how high the garages are; where the light hangs under the roof's edge, and how far that
/// stands out.
pub const DEEP: f32 = 12.0;
pub const TALL: f32 = 12.2;
pub const LIT: f32 = 9.6;
/// The upper floor.
pub const FLOOR: f32 = 6.0;
pub const EAVES: f32 = 1.9;

/// Something on the front of the garages, `x` metres thick, from `y0` to `y1` and from `z0` to `z1`.
fn front(out: &mut Shape, x: f32, (y0, y1): (f32, f32), (z0, z1): (f32, f32), paint: Paint) {
    out.block(vec3(-x, y0, z0), vec3(0.0, y1, z1), paint);
}

/// A garage of the pits with its door, a white floor with a balcony over it, and the roof's edge.
pub fn garage(number: u32) -> Shape {
    let mut out = Shape::default();
    out.of(Stuff::Concrete)
        .block(vec3(0.0, 0.0, 0.0), vec3(DEEP, TALL, BAY), GREY);
    let open = unit(number, 3) < 0.3;
    let door = if open { DARK } else { [0.7, 0.7, 0.71] };
    out.of(Stuff::Shutter);
    front(&mut out, 0.02, (0.0, 3.3), (1.0, 7.0), door);
    out.of(Stuff::Concrete);
    front(&mut out, 0.3, (0.0, 3.6), (-0.3, 0.3), WALL);
    front(&mut out, 0.01, (0.0, 3.6), (0.0, BAY), WALL);
    // White plaster, lit from under the roof, with a narrow door.
    front(&mut out, 0.03, (FLOOR, LIT), (0.0, BAY), PLASTER);
    front(&mut out, 1.6, (FLOOR - 0.2, FLOOR), (0.0, BAY), CONCRETE);
    out.of(Stuff::Sheet);
    front(&mut out, 0.5, (3.6, 4.3), (0.0, BAY), DARK);
    front(&mut out, 0.4, (4.3, FLOOR - 0.2), (0.0, BAY), WALL);
    let z = if unit(number, 4) < 0.5 { 1.8 } else { 5.6 };
    front(&mut out, 0.06, (FLOOR, FLOOR + 2.1), (z, z + 1.0), SHADE);
    // A window in a frame, a little further on.
    let z = if z < 4.0 { 5.2 } else { 1.6 };
    front(
        &mut out,
        0.07,
        (FLOOR + 1.2, FLOOR + 2.3),
        (z, z + 0.9),
        STEEL,
    );
    front(
        &mut out,
        0.08,
        (FLOOR + 1.3, FLOOR + 2.2),
        (z + 0.1, z + 0.8),
        DARK,
    );
    stored(&mut out, number);
    for y in [0.4, 0.75, 1.1] {
        out.wire(
            vec3(-1.55, FLOOR + y, 0.0),
            vec3(-1.55, FLOOR + y, BAY),
            0.04,
            STEEL,
        );
    }
    out.beam(
        vec3(-1.6, FLOOR - 0.2, 0.1),
        vec3(-1.6, LIT, 0.1),
        0.16,
        SHADE,
    );
    eaves(&mut out, number);
    out
}

/// What a crew leaves before its garage: a tool chest, a pile of tyres, a barrel.
fn stored(out: &mut Shape, number: u32) {
    const CHESTS: [Paint; 4] = [
        [0.5, 0.03, 0.025],
        [0.04, 0.1, 0.4],
        [0.5, 0.36, 0.03],
        [0.12, 0.13, 0.14],
    ];
    out.small(true);
    for i in 0..3 {
        let any = |k: u32| unit(number * 3 + i, 50 + k);
        let z = 0.4 + i as f32 * 2.6 + 1.2 * any(0);
        let (wide, high, paint) = match any(1) {
            x if x < 0.35 => (1.1, 1.0, CHESTS[(any(2) * 3.99) as usize]),
            x if x < 0.6 => (0.7, 1.15, DARK),
            x if x < 0.8 => (0.6, 0.9, CHESTS[(any(2) * 3.99) as usize]),
            _ => continue,
        };
        out.block(vec3(-1.4, 0.0, z), vec3(-0.7, high, z + wide), paint);
    }
    out.small(false);
}

/// The edge of the garages' roof: a long lamp, a broad band with names and plain panels, a railing.
fn eaves(out: &mut Shape, number: u32) {
    out.of(Stuff::Sheet);
    front(
        out,
        EAVES,
        (LIT + 0.3, TALL),
        (0.0, BAY),
        [0.11, 0.115, 0.12],
    );
    let at = |y: f32, z: f32| vec3(-EAVES - 0.03, y, z);
    let panel = |z: f32, w: f32| [at(10.2, z), at(10.2, z + w), at(11.8, z + w), at(11.8, z)];
    match unit(number, 5) {
        // The coloured ones: one reads them from far away.
        x if x < 0.55 => {
            let name = [2, 5, 6, 7, 1, 3][(unit(number, 6) * 5.99) as usize];
            out.board(panel(0.8, 6.4), name, 1.1);
        }
        x if x < 0.8 => out.face(panel(1.5, 5.0), [0.55, 0.56, 0.57]),
        x if x < 0.9 => out.face(panel(1.5, 5.0), DARK),
        _ => {}
    }
    let top = vec3(-EAVES + 0.1, TALL + 0.75, 0.0);
    out.wire(top, top + Vec3::Z * BAY, 0.12, SHADE);
    for i in 0..10 {
        let foot = top + vec3(0.0, -0.75, 0.4 + i as f32 * 0.8);
        out.beam(foot, foot + Vec3::Y * 0.75, 0.14, SHADE);
    }
    out.of(Stuff::Lamp);
    front(
        out,
        EAVES + 0.02,
        (LIT, LIT + 0.14),
        (0.15, BAY - 0.15),
        [8.0, 8.0, 7.8],
    );
}

/// The pits' ground, from the track's edge under the wall to the garages, and a line a car stays behind.
pub fn pit_lane() -> Shape {
    let mut out = Shape::default();
    let mut slab = |x0: f32, x1: f32, y: f32, paint: Paint| {
        let at = |x: f32, z: f32| vec3(x, y, z);
        out.face([at(x0, 0.0), at(x0, BAY), at(x1, BAY), at(x1, 0.0)], paint);
    };
    // In strips, as it's darker under the wall and the balcony.
    for two in [-2.55, -1.0, -0.1, 0.5, 2.0, 5.0, 9.0, 11.0, 12.2, 13.2].windows(2) {
        slab(two[0], two[1], 0.03, CONCRETE.map(|c| c * 0.55));
    }
    slab(7.0, 7.15, 0.035, WHITE);
    out
}

/// The wall between the pits and the track, and on it the dark screens people stand behind.
pub fn pit_wall(number: u32) -> Shape {
    let mut out = Shape::default();
    out.of(Stuff::Sheet);
    out.block(Vec3::ZERO, vec3(0.35, 1.25, BAY), [0.006, 0.007, 0.01]);
    out.block(vec3(-0.02, 1.25, 0.0), vec3(0.37, 1.31, BAY), SHADE);
    let at = |y: f32, z: f32| vec3(-0.03, y, z);
    let low = [at(0.15, 2.0), at(0.15, 6.0), at(1.15, 6.0), at(1.15, 2.0)];
    // Only the two on black.
    out.board(low, [4, 4, 4, 0, 0][number as usize / 2 % 5], 0.9);
    screen(&mut out, 0.35);
    screen(&mut out, 4.35);
    out
}

/// A black screen with a grid of wires before it and a brim against the rain, from `z0` along the wall.
fn screen(out: &mut Shape, z0: f32) {
    const WIDE: f32 = 3.3;
    const FOOT: f32 = 1.3;
    const HEAD: f32 = 3.6;
    let wire = [0.09, 0.105, 0.12];
    let z1 = z0 + WIDE;
    out.block(vec3(0.1, FOOT, z0), vec3(0.16, HEAD, z1), DARK);
    let (edge, bend) = (vec3(-0.5, HEAD + 0.3, 0.0), vec3(0.16, HEAD, 0.0));
    let [a, b] = [z0, z1].map(|z| Vec3::Z * z);
    out.sheet([edge + a, edge + b, bend + b, bend + a], DARK);
    // The wires, one by one.
    out.small(true);
    for i in 0..=12 {
        let z = z0 + WIDE * i as f32 / 12.0;
        out.face(
            [
                vec3(0.09, FOOT, z - 0.018),
                vec3(0.09, FOOT, z + 0.018),
                vec3(0.09, HEAD, z + 0.018),
                vec3(0.09, HEAD, z - 0.018),
            ],
            wire,
        );
        let z = Vec3::Z * z - vec3(0.02, 0.01, 0.0);
        out.beam(edge + z, bend + z, 0.03, wire);
    }
    for i in 0..=10 {
        let y = FOOT + 0.23 * i as f32;
        out.face(
            [
                vec3(0.085, y - 0.018, z0),
                vec3(0.085, y - 0.018, z1),
                vec3(0.085, y + 0.018, z1),
                vec3(0.085, y + 0.018, z0),
            ],
            wire,
        );
    }
    for at in [edge, edge.midpoint(bend), bend] {
        out.beam(at + a, at + b, 0.05, wire);
    }
    out.small(false);
    for z in [a, b] {
        out.beam(
            vec3(0.13, FOOT, 0.0) + z,
            vec3(0.13, HEAD, 0.0) + z,
            0.1,
            SHADE,
        );
    }
}
