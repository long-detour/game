//! What stands along the lap away from the start: rails and fences on both sides, walls and tyres
//! where a car comes off, boards and light masts.

use super::{
    across,
    models::Model,
    pieces::{CONCRETE, DARK, LENGTH, STEEL},
    place::{Row, What},
    shape::{Paint, Shape, unit},
    surface::Stuff,
};
use bevy::math::{Vec3, vec3};
use road::{
    Road,
    lap::{Bank, CREST, Lap},
};

const RED: Paint = [0.34, 0.02, 0.018];
const WHITE: Paint = [0.5, 0.5, 0.49];

/// Metres from the start line where the straight's own list ends, and from the lap's end where it begins.
const STRAIGHT: (f32, f32) = (345.0, 440.0);
/// From this bend on, 1/m, there's a wall, and from that one on tyres.
const WALL: f32 = 0.006;
const TYRES: f32 = 0.0125;
/// From and to along the lap: the stand on the bare bank.
const BALCONY: (f32, f32) = (3606.0, 3734.0);
/// Where one hangs in the sky: metres along, to the side, and up.
const BALLOONS: [(f32, f32, f32); 4] = [
    (340.0, -42.0, 72.0),
    (1980.0, -170.0, 85.0),
    (2980.0, -150.0, 60.0),
    (4190.0, 130.0, 75.0),
];
/// Up to here it's nearly straight.
const GENTLE: f32 = 0.004;

/// How much this side is the outside of a bend, 1/m.
fn outside(lap: &Lap, s: f32, side: f32) -> f32 {
    -lap.edges(s).bend * side
}

pub fn rows(road: &Road) -> Vec<Row> {
    let Some(lap) = road.lap() else {
        return vec![];
    };
    let mut rows = vec![];
    let many = ((lap.length() - STRAIGHT.0 - STRAIGHT.1) / LENGTH) as u32;
    for side in [-1.0f32, 1.0] {
        for i in 0..many {
            let s = STRAIGHT.0 + i as f32 * LENGTH;
            // What one sees is what stops the car.
            let (Some(a), Some(b)) = (lap.barrier(s, side), lap.barrier(s + LENGTH, side)) else {
                continue;
            };
            let mut put = |what, out: f32| {
                rows.push(Row {
                    what,
                    from: s,
                    to: s + LENGTH,
                    lateral: a + side * out,
                    end: b + side * out,
                });
            };
            let bend = outside(lap, s, side);
            put(if bend > WALL { What::Wall } else { What::Rail }, 0.0);
            if bend > TYRES {
                put(What::Tyres, -0.75);
            }
            put(What::Fence, 0.5);
            put(What::Net, 0.5);
            // Boards in groups of four, where there's a straight to read them on.
            let group = unit(i / 8, if side > 0.0 { 11 } else { 12 });
            if group < 0.16 && i % 2 == 0 && bend.abs() < GENTLE {
                put(What::Hoarding, 1.6);
            }
            // Camps behind the fence, before the trees begin, and every so often a marshal.
            let level = Bank::at(s, side).is_none() && !across::takes(s, side);
            let seats = level && group >= 0.16 && seats(i, side, bend);
            if seats {
                put(What::Terrace, 3.0);
            }
            let camp = !seats && level && unit(i / 14, if side > 0.0 { 21 } else { 22 }) < 0.3;
            if i % 90 == 40 {
                put(What::Brought(Model::Tower), 3.2);
            } else if camp && group >= 0.16 && i % 4 == 2 && bend < GENTLE {
                let what = [
                    Model::Motorhome,
                    Model::Tent,
                    Model::PaleMotorhome,
                    Model::PaleLorry,
                    Model::PaleMotorhome,
                    Model::Lorry,
                ][(unit(i, 23) * 5.99) as usize];
                put(What::Brought(what), 6.0);
            }
            if i % 24 == 12 {
                put(What::Brought(Model::Mast), 2.0);
            }
        }
    }
    rows.extend(balloons());
    rows.extend(on_the_bank());
    rows.extend(paddock());
    rows
}

/// Open seats where one sees a bend from, on its outside.
fn seats(i: u32, side: f32, bend: f32) -> bool {
    bend > GENTLE * 0.5 && unit(i / 24, if side > 0.0 { 31 } else { 32 }) < 0.6
}

fn balloons() -> impl Iterator<Item = Row> {
    BALLOONS.into_iter().map(|(at, lateral, up)| Row {
        what: What::Balloon(up),
        from: at,
        to: at,
        lateral,
        end: lateral,
    })
}

/// Behind the pit lane, past the round tower: what the teams came in, in two lines with gaps.
fn paddock() -> impl Iterator<Item = Row> {
    const FROM: f32 = 186.0;
    const PLACES: u32 = 10;
    const APART: f32 = 15.5;
    let parked = |line: u32, i: u32| {
        let model = [
            Model::PaleLorry,
            Model::Motorhome,
            Model::Lorry,
            Model::Tent,
            Model::PaleMotorhome,
            Model::PaleLorry,
        ][(unit(i + line * 50, 71) * 5.99) as usize];
        let at = FROM + i as f32 * APART + line as f32 * 5.0 + 2.0 * unit(i, 72 + line);
        let lateral = 26.0 + line as f32 * 9.0 + unit(i, 74 + line);
        Row {
            what: What::Brought(model),
            from: at,
            to: at,
            lateral,
            end: lateral,
        }
    };
    let taken = |line: u32, i: u32| unit(i + line * 50, 76) < 0.85;
    (0..2).flat_map(move |line| {
        (0..PLACES)
            .filter(move |&i| taken(line, i))
            .map(move |i| parked(line, i))
    })
}

/// On the bare bank a small stand, and a fence along its crest.
fn on_the_bank() -> [Row; 3] {
    let on_top = |what, past: f32, out: f32| Row {
        what,
        from: BALCONY.0 - past,
        to: BALCONY.1 + past,
        lateral: -CREST - out,
        end: -CREST - out,
    };
    [
        on_top(What::Fence, 40.0, 0.0),
        on_top(What::Net, 40.0, 0.0),
        on_top(What::Stand(7), 0.0, 3.0),
    ]
}

pub fn wall(number: u32) -> Shape {
    let mut out = Shape::default();
    let paint = if number % 2 == 0 {
        RED
    } else {
        CONCRETE.map(|c| c * 1.3)
    };
    out.block(Vec3::ZERO, vec3(0.3, 1.1, LENGTH), paint);
    out
}

/// Four tyres high, each stack round in front.
pub fn tyres(number: u32) -> Shape {
    const HIGH: f32 = 0.24;
    const STACKS: u32 = 8;
    let wide = LENGTH / STACKS as f32;
    let paint = if number % 2 == 0 { RED } else { WHITE };
    let mut out = Shape::default();
    out.of(Stuff::Sheet);
    for stack in 0..STACKS {
        let middle = (stack as f32 + 0.5) * wide;
        // From one side round the front to the other, seen from above.
        let rim = |i: usize, r: f32| {
            let (x, z) = [
                (1.0, -1.0),
                (0.3, -0.8),
                (0.0, -0.3),
                (0.0, 0.3),
                (0.3, 0.8),
                (1.0, 1.0),
            ][i];
            vec3(0.33 - (1.0 - x) * r, 0.0, middle + z * r)
        };
        for tyre in 0..4 {
            let y = tyre as f32 * HIGH;
            for i in 0..5 {
                // Out to the tread and in again to the gap above it.
                for (y0, r0, y1, r1, tone) in
                    [(0.0, 0.25, 0.1, 0.32, 0.5), (0.1, 0.32, HIGH, 0.25, 1.0)]
                {
                    let at = |i, r, h: f32| rim(i, r) + Vec3::Y * (y + h);
                    let face = [
                        at(i, r0, y0),
                        at(i + 1, r0, y0),
                        at(i + 1, r1, y1),
                        at(i, r1, y1),
                    ];
                    out.face(face, paint.map(|c| c * tone));
                }
            }
        }
        let top = Vec3::Y * 4.0 * HIGH;
        let edge = |i| rim(i, 0.25) + top;
        out.face(
            [edge(1), edge(2), edge(3), edge(4)].map(|p| p),
            paint.map(|c| c * 0.6),
        );
        out.face([edge(0), edge(1), edge(4), edge(5)], DARK);
    }
    out
}

/// Eight steps of concrete, a row of folding seats on each, all up: mostly dark, some pale in blocks.
pub fn terrace(number: u32) -> Shape {
    const ROWS: u32 = 8;
    const DEEP: f32 = 0.8;
    const RISE: f32 = 0.42;
    let mut out = Shape::default();
    out.of(Stuff::Concrete);
    let strip = |out: &mut Shape, (x0, y0): (f32, f32), (x1, y1): (f32, f32), paint: Paint| {
        let at = |x: f32, y: f32, z: f32| vec3(x, y, z);
        out.face(
            [
                at(x0, y0, 0.0),
                at(x0, y0, LENGTH),
                at(x1, y1, LENGTH),
                at(x1, y1, 0.0),
            ],
            paint,
        );
    };
    for row in 0..ROWS {
        let (x, y) = (row as f32 * DEEP, 0.7 + row as f32 * RISE);
        let low = if row == 0 { -0.3 } else { y - RISE };
        strip(&mut out, (x, low), (x, y), CONCRETE.map(|c| c * 0.8));
        strip(&mut out, (x, y), (x + DEEP, y), CONCRETE);
        // Letters or a pattern, as one sees them when nobody sits there.
        let pale = unit(number / 2, 90 + row / 3) < 0.35;
        let paint = if pale {
            [0.5, 0.5, 0.49]
        } else {
            [0.035, 0.04, 0.05]
        };
        strip(&mut out, (x + 0.45, y + 0.12), (x + 0.55, y + 0.62), paint);
    }
    let (back, top) = (ROWS as f32 * DEEP, 0.7 + (ROWS - 1) as f32 * RISE);
    let rail = vec3(back, top + 1.0, 0.0);
    out.of(Stuff::Sheet)
        .wire(rail, rail + Vec3::Z * LENGTH, 0.06, STEEL);
    out.beam(vec3(back, top, 0.0), rail, 0.07, STEEL);
    out
}

/// A name on two posts, as high as the fence.
pub fn hoarding(number: u32) -> Shape {
    let mut out = Shape::default();
    let (low, high) = (1.5, 3.7);
    out.of(Stuff::Sheet);
    out.block(vec3(0.0, low, 0.0), vec3(0.08, high, LENGTH * 1.8), DARK);
    for z in [0.8, LENGTH * 1.8 - 0.8] {
        out.block(
            vec3(0.08, 0.0, z),
            vec3(0.2, high, z + 0.12),
            STEEL.map(|c| c * 0.6),
        );
    }
    let at = |y: f32, z: f32| vec3(-0.01, y, z);
    let far = (high - low) * 4.0;
    out.board(
        [
            at(low, 0.1),
            at(low, 0.1 + far),
            at(high, 0.1 + far),
            at(high, 0.1),
        ],
        number / 8 % 8,
        0.95,
    );
    out
}
