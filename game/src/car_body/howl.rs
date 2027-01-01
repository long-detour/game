//! Where the Iron Howl opens, see `tools/painted.py`: its doors and its bonnet. Its tail is one piece.

use super::{
    lids::Lid,
    panels::{BONNET as LID, DOORS},
};
use bevy::prelude::*;
use coach::Hinge;

pub const BONNET: Lid = Lid {
    half: 0.60,
    z: [-1.77, -0.75],
};

pub fn hinge(panel: usize) -> Hinge {
    match panel {
        LID => bonnet(),
        _ if DOORS.contains(&panel) => door(if panel == DOORS[0] { -1.0 } else { 1.0 }),
        _ => tail(),
    }
}

/// `side` is -1 for the left one and 1 for the right.
fn door(side: f32) -> Hinge {
    let out = |x: f32, y: f32, z: f32| Vec3::new(x * side, y, z);
    Hinge {
        at: out(0.69, 0.53, -0.61),
        axis: Vec3::Y * side,
        opens: 1.1,
        carries: Vec3::Z * 0.02,
        latch: out(0.68, 0.56, 0.20),
        beside: [out(0.74, 0.55, -1.4), out(0.74, 0.55, 1.1)],
        springs: 0.035,
        // Its post stands where the nose still folds, so it moves a long way before the hinges give.
        tears: 0.45,
        middle: out(0.63, 0.62, -0.2),
    }
}

/// The engine stands through a hole in it, so it opens a little and then comes off.
fn bonnet() -> Hinge {
    let [front, rear] = BONNET.z;
    Hinge {
        at: Vec3::new(0.0, 0.86, rear),
        axis: Vec3::X,
        opens: 0.40,
        carries: Vec3::ZERO,
        latch: Vec3::new(0.0, 0.72, front),
        beside: [Vec3::new(-0.7, 0.6, front), Vec3::new(0.7, 0.6, front)],
        springs: 0.16,
        tears: 0.50,
        middle: Vec3::new(0.0, 0.80, (front + rear) / 2.0),
    }
}

/// Nothing opens there, whatever hits it.
fn tail() -> Hinge {
    Hinge {
        springs: f32::INFINITY,
        tears: f32::INFINITY,
        ..bonnet()
    }
}
