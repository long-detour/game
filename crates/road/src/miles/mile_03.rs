//! Mile 3: over a bare pass between rocky hills, and through the storm that hangs there.

use crate::{
    Kind, Mile, Side,
    Step::*,
    noise::{hills, smoothstep},
};

pub fn mile() -> Mile {
    Mile::new("Mile 3", "mighty-raven-66")
        .route(&[
            Straight(130.0),
            // Up towards the cloud, in wide bends: the road is about to get slippery.
            Right {
                radius: 220.0,
                angle: 38.0,
            },
            Straight(30.0),
            Left {
                radius: 170.0,
                angle: 70.0,
            },
            Straight(60.0),
            Right {
                radius: 170.0,
                angle: 64.0,
            },
            // The pass.
            Straight(50.0),
            Left {
                radius: 190.0,
                angle: 52.0,
            },
            Straight(90.0),
            Right {
                radius: 260.0,
                angle: 20.0,
            },
        ])
        .grades(&[
            (80.0, 0.0),
            (240.0, 4.5),
            (520.0, 6.0),
            (700.0, 3.0),
            (820.0, 0.0),
            (940.0, -4.5),
            (1120.0, -6.5),
            (1330.0, -2.0),
            (1450.0, 0.0),
        ])
        // Over well before the end: on the way down the stars come out.
        .storm(120.0, 1260.0)
        .land(|l| {
            let side = l.across.abs();
            // A saddle: the hills on both sides are highest where the road is.
            let pass = smoothstep(150.0, 700.0, -l.z) * (1.0 - smoothstep(850.0, 1350.0, -l.z));
            let rise = 0.10 * side + (40.0 + 60.0 * pass) * smoothstep(50.0, 420.0, side);
            let crags = hills(l.x, l.z, 120.0, 5, 41) * (3.0 + 0.09 * side.min(300.0));
            l.level + rise + crags
        })
        .trees(|l| {
            // A few bent pines low down, and none at the top.
            let low =
                1.0 - smoothstep(200.0, 480.0, -l.z) * (1.0 - smoothstep(1050.0, 1400.0, -l.z));
            low * (0.18 + 0.5 * hills(l.x, l.z, 60.0, 2, 43))
        })
        .puddle(372.0, 2.4, 1.0)
        .puddle(498.0, -1.4, 1.3)
        .puddle(655.0, 2.7, 0.9)
        .puddle(842.0, 1.6, 1.5)
        .puddle(858.0, -2.2, 1.1)
        .puddle(1012.0, 2.3, 1.0)
        .puddle(1118.0, -1.0, 1.2)
        .puddle(1136.0, 2.4, 1.2)
        .rail(585.0, 775.0, Side::Left)
        .rail(835.0, 995.0, Side::Right)
        .place(Kind::BendRight, 515.0, 7.0)
        .place(Kind::Pine, 805.0, 13.0)
}
