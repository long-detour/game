//! Mile 1: along a wooded hillside, up to a view over a lake, and down through fast bends.
//! The hill is on the right, the lake and the evening sun on the left.

use crate::{
    Kind, Mile, Side,
    Step::*,
    noise::{hills, smoothstep},
};

pub fn mile() -> Mile {
    Mile::new(
        "Mile 1",
        "mighty-raven-66, tidy-pepper-76, silver-cocoa-53, brisk-sage-99",
    )
    .route(&[
        Straight(110.0),
        // Up through the woods: long, easy bends that tighten.
        Right {
            radius: 190.0,
            angle: 32.0,
        },
        Straight(20.0),
        Left {
            radius: 130.0,
            angle: 58.0,
        },
        Straight(15.0),
        Right {
            radius: 85.0,
            angle: 62.0,
        },
        // Over the top, past the view.
        Left {
            radius: 260.0,
            angle: 30.0,
        },
        Straight(45.0),
        // Down: one tight bend, then room to go fast.
        Left {
            radius: 60.0,
            angle: 66.0,
        },
        Right {
            radius: 75.0,
            angle: 72.0,
        },
        Straight(50.0),
        Left {
            radius: 210.0,
            angle: 40.0,
        },
        Right {
            radius: 240.0,
            angle: 28.0,
        },
    ])
    .grades(&[
        (60.0, 0.0),
        (200.0, 4.0),
        (420.0, 6.0),
        (560.0, 4.5),
        (690.0, 2.0),
        (790.0, 0.0),
        (900.0, -4.5),
        (1080.0, -6.5),
        (1185.0, -3.0),
        // A dip and a crest that you feel in your stomach.
        (1232.0, -6.0),
        (1288.0, 5.0),
        (1345.0, -4.5),
        (1420.0, -1.0),
        (1500.0, 0.0),
    ])
    .water(-9.0)
    .land(|l| {
        let right = l.across.max(0.0);
        let left = (-l.across).max(0.0);
        // The hillside, steeper higher up, with folds running down it.
        let hill = 0.20 * right + 55.0 * smoothstep(60.0, 420.0, right);
        let folds = hills(l.x, l.z, 170.0, 4, 11) * (2.5 + 0.10 * right.min(250.0));
        // The slope to the lake, its bed, and the far shore.
        let shore = 190.0 + 45.0 * hills(l.z, 3.0, 260.0, 2, 23);
        // Steepest right beside the road, or the slope itself would hide the lake.
        let along = (left / shore).min(1.0);
        let down = (l.level + 9.0) * (1.0 - (1.0 - along) * (1.0 - along));
        let bed = 7.0 * smoothstep(shore - 25.0, shore + 60.0, left);
        let far = 75.0 * smoothstep(560.0, 1000.0, left);
        l.level + hill + folds - down - bed + far
    })
    .trees(|l| {
        let clumps = hills(l.x, l.z, 70.0, 2, 31);
        let woods = if l.across > 0.0 { 0.62 } else { 0.30 };
        // Open slopes on the lake side: a first glimpse, the view from the top, and the way down.
        let gap = |from: f32, to: f32| {
            smoothstep(from - 40.0, from, -l.z) * (1.0 - smoothstep(to, to + 40.0, -l.z))
        };
        let open = if l.across < 0.0 {
            gap(430.0, 500.0) + gap(610.0, 800.0) + gap(1090.0, 1220.0)
        } else {
            // And a meadow on the hill's side.
            gap(190.0, 280.0) * (1.0 - smoothstep(60.0, 110.0, l.across))
        };
        ((woods + 0.75 * clumps) * (1.0 - open)).clamp(0.0, 0.9)
    })
    .lay_by(735.0, 835.0, Side::Left, 9.0)
    .rail(745.0, 825.0, Side::Left)
    .rail(880.0, 985.0, Side::Right)
    .place(Kind::Bench, 785.0, -11.5)
    .place(Kind::BendLeft, 815.0, 7.0)
    // Single oaks, where the road turns and you look at them for a while.
    .place(Kind::Broadleaf, 292.0, 17.0)
    .place(Kind::Broadleaf, 505.0, -19.0)
    .place(Kind::Broadleaf, 868.0, -21.0)
    .place(Kind::Broadleaf, 1172.0, 18.0)
    .place(Kind::Broadleaf, 1330.0, -18.0)
}
