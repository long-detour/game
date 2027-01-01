//! Where the Ironvale GT opens, see `tools/ironvale.py`: it's the artist's, and its hinges are theirs.

use super::lids::Lid;
use bevy::prelude::*;
use coach::Hinge;

pub const BONNET: Lid = Lid {
    half: 0.56,
    z: [-2.01, -0.65],
};
pub const BOOT: Lid = Lid {
    half: 0.57,
    z: [1.63, 2.05],
};

/// `side` is -1 for the left one and 1 for the right.
pub fn door(side: f32) -> Hinge {
    let out = |x: f32, y: f32, z: f32| Vec3::new(x * side, y, z);
    Hinge {
        at: out(0.765, 0.50, -0.49),
        axis: Vec3::Y * side,
        opens: 1.15,
        carries: Vec3::Z * 0.034,
        latch: out(0.77, 0.56, 0.56),
        beside: [out(0.78, 0.60, -1.4), out(0.78, 0.60, 1.3)],
        springs: 0.035,
        tears: 0.15,
        middle: out(0.73, 0.62, 0.04),
    }
}

pub fn bonnet() -> Hinge {
    let [front, rear] = BONNET.z;
    Hinge {
        at: Vec3::new(0.0, 0.775, rear - 0.02),
        axis: Vec3::X,
        opens: 1.05,
        carries: Vec3::NEG_Z * 0.02,
        latch: Vec3::new(0.0, 0.70, front),
        beside: [Vec3::new(-0.7, 0.6, front), Vec3::new(0.7, 0.6, front)],
        springs: 0.16,
        tears: 0.62,
        middle: Vec3::new(0.0, 0.75, (front + rear) / 2.0),
    }
}

pub fn boot() -> Hinge {
    let [front, rear] = BOOT.z;
    Hinge {
        at: Vec3::new(0.0, 0.775, front + 0.02),
        axis: Vec3::NEG_X,
        opens: 1.25,
        carries: Vec3::Z * 0.02,
        latch: Vec3::new(0.0, 0.79, rear),
        beside: [Vec3::new(-0.7, 0.6, rear), Vec3::new(0.7, 0.6, rear)],
        springs: 0.14,
        tears: 0.55,
        middle: Vec3::new(0.0, 0.79, (front + rear) / 2.0),
    }
}
