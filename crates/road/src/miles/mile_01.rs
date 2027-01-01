//! Mile 1: along a wooded hillside, up to a view over a lake, and down through fast bends.
//! The hill is on the right, the lake and the evening sun on the left.

use crate::{
    Along, Kind, Land, Mile, Side,
    Step::{self, *},
    noise::{hills, smoothstep},
};

const ROUTE: [Step; 14] = [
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
    // Over the top in one long left, until the lake and the sun are straight ahead...
    Left {
        radius: 165.0,
        angle: 76.0,
    },
    Straight(50.0),
    // ...and right again along the edge.
    Right {
        radius: 62.0,
        angle: 72.0,
    },
    Straight(12.0),
    Left {
        radius: 100.0,
        angle: 54.0,
    },
    Straight(30.0),
    // Down, with room to go fast.
    Right {
        radius: 210.0,
        angle: 44.0,
    },
    Left {
        radius: 240.0,
        angle: 22.0,
    },
];

pub fn mile() -> Mile {
    Mile::new(
        "Mile 1",
        "mighty-raven-66, tidy-pepper-76, silver-cocoa-53, brisk-sage-99",
    )
    .route(&ROUTE)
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
    .land(land)
    .trees(trees)
    .lay_by(805.0, 905.0, Side::Left, 9.0)
    .rail(815.0, 1015.0, Side::Left)
    .rail(326.0, 520.0, Side::Left)
    .row(Along::Poles, 14.0, 790.0, 9.7)
    .row(Along::Fence, 34.0, 268.0, -9.2)
    .row(Along::Wall, 172.0, 239.3, 12.0)
    .row(Along::Wall, 244.3, 318.0, 12.0)
    // A place to stop above the lake, and a barn on the meadow before it.
    .lay_by(372.0, 452.0, Side::Left, 6.5)
    .stands(Along::Table, 414.0, -9.9)
    .stands(Along::Barrel, 421.5, -10.9)
    .stands(Along::Tyre, 423.0, -10.7)
    .stands(Along::Barn, 268.0, 34.0)
    // The way up to it, for whoever it belongs to.
    .drive(&[
        (238.5, 3.4),
        (239.3, 7.0),
        (241.6, 12.0),
        (246.5, 19.0),
        (253.0, 24.5),
        (260.5, 28.0),
    ])
    .row(Along::Gate, 239.7, 243.7, 12.0)
    .stands(Along::Letterbox, 234.6, 5.9)
    .place(Kind::Bench, 868.0, -11.3)
    .place(Kind::BendRight, 878.0, 7.0)
    // Single oaks, where the road turns and you look at them for a while.
    .place(Kind::Broadleaf, 292.0, 17.0)
    .place(Kind::Broadleaf, 505.0, -19.0)
    .place(Kind::Broadleaf, 1172.0, 18.0)
    .place(Kind::Broadleaf, 1395.0, 18.0)
}

fn land(l: Land) -> f32 {
    let right = l.across.max(0.0);
    let left = (-l.across).max(0.0);
    // The hillside, steeper higher up, with folds running down it.
    let hill = 0.20 * right + 55.0 * smoothstep(60.0, 420.0, right);
    let folds = hills(l.x, l.z, 170.0, 4, 11) * (2.5 + 0.10 * right.min(250.0));
    // The slope to the lake, its bed, and the far shore.
    // It comes closest below the view.
    let bay = smoothstep(660.0, 860.0, -l.z) * (1.0 - smoothstep(900.0, 1100.0, -l.z));
    let shore = 190.0 + 45.0 * hills(l.z, 3.0, 260.0, 2, 23) - 60.0 * bay;
    // Steepest right beside the road, or the slope itself would hide the lake.
    let along = (left / shore).min(1.0);
    let down = (l.level + 9.0) * (1.0 - (1.0 - along) * (1.0 - along));
    let bed = 7.0 * smoothstep(shore - 25.0, shore + 60.0, left);
    let far = 75.0 * smoothstep(560.0, 1000.0, left);
    l.level + hill + folds - down - bed + far
}

fn trees(l: Land) -> f32 {
    let clumps = hills(l.x, l.z, 70.0, 2, 31);
    let woods = if l.across > 0.0 { 0.62 } else { 0.30 };
    // Open slopes on the lake side: a first glimpse, the view from the top, and the way down.
    let gap = |from: f32, to: f32| {
        smoothstep(from - 40.0, from, -l.z) * (1.0 - smoothstep(to, to + 40.0, -l.z))
    };
    let open = if l.across < 0.0 {
        gap(430.0, 500.0) + gap(690.0, 960.0) + gap(1110.0, 1230.0)
    } else {
        // And a clearing on the hill's side, with single trees in it.
        gap(190.0, 280.0) * (1.0 - smoothstep(30.0, 60.0, l.across)) * 0.78
    };
    ((woods + 0.75 * clumps) * (1.0 - open)).clamp(0.0, 0.9)
}
