//! What the boat is made of: planks from the bow at -Z to the stern, and an oar. The water is at 0.

use crate::roadside::Parts;
use bevy::prelude::*;

/// From bow to stern: how far along, half as wide, the keel's height and the edge's.
const RIBS: [[f32; 4]; 9] = [
    [-1.78, 0.03, 0.14, 0.50],
    [-1.55, 0.20, 0.02, 0.46],
    [-1.20, 0.38, -0.13, 0.42],
    [-0.75, 0.53, -0.16, 0.38],
    [-0.20, 0.61, -0.17, 0.36],
    [0.35, 0.62, -0.17, 0.35],
    [0.85, 0.58, -0.15, 0.36],
    [1.25, 0.51, -0.12, 0.38],
    [1.58, 0.43, -0.06, 0.41],
];
/// How each rib bends, from the keel to the edge: shares of its width and of its height.
const BEND: [[f32; 2]; 5] = [
    [0.0, 0.0],
    [0.52, 0.10],
    [0.80, 0.34],
    [0.94, 0.68],
    [1.0, 1.0],
];
/// The boards you stand on: over the water, or it would show inside.
const FLOOR: f32 = 0.07;
const WHITE: [f32; 3] = [0.62, 0.60, 0.54];
const RED: [f32; 3] = [0.34, 0.045, 0.03];
const WOOD: [f32; 3] = [0.30, 0.165, 0.075];
const DARK: [f32; 3] = [0.20, 0.105, 0.05];
/// Where the oars lie on the edge.
pub const LOCK: Vec3 = Vec3::new(0.63, 0.42, -0.32);

fn point(rib: usize, bend: usize, side: f32, thin: f32) -> Vec3 {
    let [z, wide, keel, edge] = RIBS[rib];
    let [out, up] = BEND[bend];
    Vec3::new(
        side * (wide * out - thin).max(0.0),
        keel + (edge - keel) * up + if bend == 0 { thin } else { 0.0 },
        z,
    )
}

/// Half as wide as the inside is at the height of the floor.
fn floor(rib: usize) -> f32 {
    let mut wide = 0.0;
    for bend in 1..BEND.len() {
        let (a, b) = (point(rib, bend - 1, 1.0, 0.02), point(rib, bend, 1.0, 0.02));
        if a.y <= FLOOR && b.y > FLOOR {
            wide = a.x + (b.x - a.x) * (FLOOR - a.y) / (b.y - a.y);
        }
    }
    // Into the planks, so that no water shows beside it.
    wide + 0.015
}

pub fn boat() -> Mesh {
    let mut parts = Parts::default();
    for rib in 1..RIBS.len() {
        sides(&mut parts, rib);
        boards(&mut parts, rib);
    }
    fittings(&mut parts);
    parts.mesh()
}

/// Both sides from one rib to the next, outside and in, with the edge on top.
fn sides(parts: &mut Parts, rib: usize) {
    let mut plank = |corners: [Vec3; 4], colour| {
        parts.quad(Transform::IDENTITY, corners, [[0.0; 2]; 4], colour);
    };
    for side in [-1.0, 1.0] {
        for bend in 1..BEND.len() {
            let skin = |thin| {
                [
                    point(rib - 1, bend - 1, side, thin),
                    point(rib, bend - 1, side, thin),
                    point(rib, bend, side, thin),
                    point(rib - 1, bend, side, thin),
                ]
            };
            let turned = |[a, b, c, d]: [Vec3; 4], over: bool| {
                if over { [d, c, b, a] } else { [a, b, c, d] }
            };
            let outside = if bend == 4 { RED } else { WHITE };
            plank(turned(skin(0.0), side > 0.0), outside);
            plank(
                turned(skin(0.025), side < 0.0),
                if bend % 2 == 0 { WOOD } else { DARK },
            );
        }
        // The edge, wide enough to hold on to.
        let edge =
            |rib: usize, out: f32| point(rib, 4, side, 0.0) + Vec3::new(side * out, 0.012, 0.0);
        let top = [
            edge(rib - 1, -0.045),
            edge(rib, -0.045),
            edge(rib, 0.02),
            edge(rib - 1, 0.02),
        ];
        plank(
            if side > 0.0 {
                top
            } else {
                [top[3], top[2], top[1], top[0]]
            },
            WOOD,
        );
    }
}

/// The floor from one rib to the next.
fn boards(parts: &mut Parts, rib: usize) {
    let mut plank = |corners: [Vec3; 4], colour| {
        parts.quad(Transform::IDENTITY, corners, [[0.0; 2]; 4], colour);
    };
    let (a, b) = (floor(rib - 1), floor(rib));
    let at = |x: f32, rib: usize| Vec3::new(x, FLOOR, RIBS[rib][0]);
    // Four boards, not all of one tree.
    for board in 0..4 {
        let share = |k: usize| k as f32 * 0.5 - 1.0;
        let (l, r) = (share(board), share(board + 1));
        let colour = if board % 2 == 0 { WOOD } else { DARK };
        plank(
            [
                at(a * l, rib - 1),
                at(b * l, rib),
                at(b * r, rib),
                at(a * r, rib - 1),
            ],
            colour,
        );
    }
}

/// The stern, the seats, and what holds the oars.
fn fittings(parts: &mut Parts) {
    let here = Transform::IDENTITY;
    // The stern.
    let last = RIBS.len() - 1;
    for bend in 1..BEND.len() {
        let [a, b] = [bend - 1, bend].map(|bend| point(last, bend, 1.0, 0.0));
        let mirror = |p: Vec3| p * Vec3::new(-1.0, 1.0, 1.0);
        let colour = if bend == 4 { RED } else { WHITE };
        let board = [mirror(a), a, b, mirror(b)];
        parts.quad(here, board, [[0.0; 2]; 4], colour);
        let inside = board.map(|p| p - Vec3::Z * 0.03);
        let [a, b, c, d] = inside;
        parts.quad(here, [d, c, b, a], [[0.0; 2]; 4], WOOD);
    }
    // Boards at the bow, for whoever comes along.
    for (z, wide) in [
        (-1.28, 0.27),
        (-1.13, 0.33),
        (-0.98, 0.39),
        (-0.83, 0.43),
        (-0.68, 0.47),
    ] {
        let half = Vec3::new(wide, 0.0, 0.07);
        let at = Vec3::new(0.0, 0.20, z);
        parts.block(here, at - half, at + half + Vec3::Y * 0.035, WOOD);
    }
    // Where you sit, and one behind you.
    for (z, wide) in [(0.42, 0.54), (1.2, 0.44)] {
        parts.block(
            here,
            Vec3::new(-wide, 0.20, z - 0.13),
            Vec3::new(wide, 0.235, z + 0.13),
            WOOD,
        );
    }
    for side in [-1.0, 1.0] {
        let lock = LOCK * Vec3::new(side, 1.0, 1.0);
        parts.block(
            here,
            lock - Vec3::new(0.02, 0.06, 0.03),
            lock + Vec3::new(0.02, -0.012, 0.03),
            DARK,
        );
    }
}

/// It turns round 0, where it lies on the edge; the blade is at +X.
pub fn oar() -> Mesh {
    let mut parts = Parts::default();
    let here = Transform::IDENTITY;
    let thick = Vec3::new(0.0, 0.018, 0.018);
    parts.block(here, Vec3::X * -0.52 - thick, Vec3::X * 1.35 + thick, WOOD);
    let blade = Vec3::new(0.0, 0.065, 0.008);
    parts.block(here, Vec3::X * 1.25 - blade, Vec3::X * 1.75 + blade, WHITE);
    parts.mesh()
}
