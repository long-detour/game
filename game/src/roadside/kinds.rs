//! The kinds of things a car knocks over: how big they are, and how they fall.

use crate::tumble::Shape;
use bevy::prelude::*;
use road::Kind;

/// A kind of thing. Heights are above the ground, in metres.
pub struct Thing {
    /// Where its weight is. Its corners are around that.
    pub middle: f32,
    /// Where a car hits it.
    pub struck: f32,
    pub shape: Shape<'static>,
    /// Kilojoules in its metal when it's hit hard, for the sound. 0: it's plastic.
    pub metal: f32,
}

pub const CONE: Thing = Thing {
    middle: 0.18,
    struck: 0.26,
    shape: Shape {
        corners: &[
            Vec3::new(-0.19, -0.18, -0.19),
            Vec3::new(0.19, -0.18, -0.19),
            Vec3::new(-0.19, -0.18, 0.19),
            Vec3::new(0.19, -0.18, 0.19),
            Vec3::new(0.0, 0.54, 0.0),
        ],
        thick: 0.0,
        inertia: 0.05,
        air: 0.025,
        spins: 25.0,
    },
    metal: 0.0,
};

pub const POST: Thing = Thing {
    middle: 0.42,
    struck: 0.5,
    shape: Shape {
        corners: &[
            Vec3::new(-0.045, -0.42, 0.0),
            Vec3::new(0.045, -0.42, 0.0),
            Vec3::new(-0.045, 0.58, 0.0),
            Vec3::new(0.045, 0.58, 0.0),
        ],
        thick: 0.02,
        inertia: 0.09,
        air: 0.02,
        spins: 25.0,
    },
    metal: 0.0,
};

pub const BEND: Thing = Thing {
    middle: 1.6,
    struck: 0.5,
    shape: Shape {
        corners: &[
            Vec3::new(0.0, -1.6, -0.02),
            Vec3::new(0.0, 1.0, -0.02),
            Vec3::new(-0.54, 0.45, 0.0),
            Vec3::new(0.54, 0.45, 0.0),
        ],
        thick: 0.015,
        inertia: 0.6,
        air: 0.02,
        spins: 25.0,
    },
    metal: 3.0,
};

pub const CHEVRON: Thing = Thing {
    middle: 1.15,
    struck: 0.5,
    shape: Shape {
        corners: &[
            Vec3::new(0.0, -1.15, -0.02),
            Vec3::new(-0.3, 0.675, 0.0),
            Vec3::new(0.3, 0.675, 0.0),
            Vec3::new(-0.3, -0.075, 0.0),
            Vec3::new(0.3, -0.075, 0.0),
        ],
        thick: 0.015,
        inertia: 0.35,
        air: 0.02,
        spins: 25.0,
    },
    metal: 2.0,
};

pub const DETOUR: Thing = Thing {
    middle: 1.2,
    struck: 0.5,
    shape: Shape {
        corners: &[
            Vec3::new(-0.6, -1.2, -0.03),
            Vec3::new(0.6, -1.2, -0.03),
            Vec3::new(-0.9, 0.75, 0.0),
            Vec3::new(0.9, 0.75, 0.0),
            Vec3::new(-0.9, -0.25, 0.0),
            Vec3::new(0.9, -0.25, 0.0),
        ],
        thick: 0.02,
        inertia: 0.5,
        air: 0.02,
        spins: 25.0,
    },
    metal: 4.0,
};

/// All that `thing` knows.
pub const KINDS: [Kind; 7] = [
    Kind::Cone,
    Kind::Post,
    Kind::BendLeft,
    Kind::BendRight,
    Kind::ChevronLeft,
    Kind::ChevronRight,
    Kind::Detour,
];

/// `None`: it stands there whatever comes, or it's a plant.
pub fn thing(kind: Kind) -> Option<&'static Thing> {
    match kind {
        Kind::Cone => Some(&CONE),
        Kind::Post => Some(&POST),
        Kind::BendLeft | Kind::BendRight => Some(&BEND),
        Kind::ChevronLeft | Kind::ChevronRight => Some(&CHEVRON),
        Kind::Detour => Some(&DETOUR),
        Kind::Pine
        | Kind::Broadleaf
        | Kind::Bush
        | Kind::Rock
        | Kind::MileSign
        | Kind::Bench
        | Kind::Cafe
        | Kind::Lighthouse => None,
    }
}
