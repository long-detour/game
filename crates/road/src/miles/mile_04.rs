//! Mile 4: down a dark hillside in tight bends, one after the other, to a fjord, and along it.
//! The hill is on the right, the water and the moon on the left.

use crate::{
    Kind, Land, Mile, Side,
    Step::{self, *},
    noise::{hills, lerp, smoothstep},
};

/// How high the fjord lies, from where the mile begins.
const FJORD: f32 = -41.5;

/// The middle of an island in it, in the mile's own coordinates: 195 m left of the road at 1100 m.
const ISLE: (f32, f32) = (-147.6, -1029.2);

const ROUTE: [Step; 16] = [
    Straight(110.0),
    Right {
        radius: 130.0,
        angle: 38.0,
    },
    Straight(20.0),
    // Down: each bend begins where the last one ends.
    Left {
        radius: 62.0,
        angle: 84.0,
    },
    Straight(12.0),
    Right {
        radius: 54.0,
        angle: 94.0,
    },
    Straight(12.0),
    Left {
        radius: 50.0,
        angle: 98.0,
    },
    Straight(25.0),
    Right {
        radius: 52.0,
        angle: 100.0,
    },
    Straight(12.0),
    Left {
        radius: 70.0,
        angle: 88.0,
    },
    // The water, all at once, and room to breathe.
    Right {
        radius: 110.0,
        angle: 58.0,
    },
    Straight(70.0),
    Left {
        radius: 260.0,
        angle: 40.0,
    },
    Right {
        radius: 300.0,
        angle: 20.0,
    },
];

pub fn mile() -> Mile {
    Mile::new("Mile 4", "mighty-raven-66")
        .route(&ROUTE)
        .grades(&[(70.0, 0.0), (180.0, -5.0), (800.0, -5.0), (960.0, 0.0)])
        .water(FJORD)
        .land(land)
        .trees(trees)
        // Outside the bends that turn away from the drop.
        .rail(395.0, 490.0, Side::Left)
        .rail(670.0, 775.0, Side::Left)
        .rail(945.0, 1190.0, Side::Left)
        // To stop, and look at the water.
        .lay_by(1080.0, 1170.0, Side::Left, 8.0)
        .place(Kind::Bench, 1125.0, -10.4)
        // On the island: you can row there.
        .place(Kind::Lighthouse, 1100.0, -195.0)
        .place(Kind::Bench, 1097.0, -186.0)
        .place(Kind::Pine, 1111.0, -198.0)
        .place(Kind::Pine, 1107.5, -204.0)
        .place(Kind::Pine, 1114.0, -193.0)
        .place(Kind::Bush, 1094.0, -199.0)
        .place(Kind::Bush, 1091.0, -190.0)
        .place(Kind::Bush, 1101.0, -184.0)
        .place(Kind::Bush, 1106.0, -188.0)
        .place(Kind::Bush, 1098.0, -206.0)
        .place(Kind::Bush, 1104.0, -209.0)
        .place(Kind::Bush, 1088.0, -203.0)
        .place(Kind::Bush, 1113.0, -201.0)
        .place(Kind::Bush, 1116.0, -189.0)
        .place(Kind::Bush, 1109.0, -179.0)
        .place(Kind::Bush, 1095.0, -179.0)
        .place(Kind::Bush, 1087.0, -195.0)
        .place(Kind::Rock, 1083.0, -181.0)
        .place(Kind::Rock, 1079.5, -190.0)
        .place(Kind::Rock, 1085.0, -212.0)
        .place(Kind::Rock, 1097.0, -217.0)
        .place(Kind::Rock, 1121.0, -204.0)
        .place(Kind::Rock, 1118.0, -182.0)
        .place(Kind::Rock, 1108.0, -173.5)
        .place(Kind::BendLeft, 262.0, 7.0)
        .place(Kind::Pine, 1330.0, 15.0)
}

fn land(l: Land) -> f32 {
    let right = l.across.max(0.0);
    let left = (-l.across).max(0.0);
    let hill = 0.18 * right + 90.0 * smoothstep(70.0, 480.0, right);
    let folds = hills(l.x, l.z, 150.0, 4, 61) * (1.5 + 0.09 * right.min(280.0));
    // Down to the water, its bed, and a steep far shore.
    // The higher the road, the farther off the water: else it's a cliff.
    let high = l.level - FJORD;
    let shore = 70.0 + 3.0 * high + 25.0 * hills(l.z, 5.0, 230.0, 2, 67);
    let along = (left / shore).min(1.0);
    let down = high * (1.0 - (1.0 - along) * (1.0 - along));
    let bed = 8.0 * smoothstep(shore - 20.0, shore + 60.0, left);
    let far = 150.0 * smoothstep(480.0, 950.0, left);
    let isle = smoothstep(
        47.0,
        13.0,
        from_isle(l) + 5.0 * hills(l.x, l.z, 24.0, 2, 73),
    );
    lerp(
        l.level + hill + folds - down - bed + far,
        FJORD + 4.6 + 0.5 * hills(l.x, l.z, 17.0, 2, 79),
        isle,
    )
}

fn from_isle(l: Land) -> f32 {
    (l.x - ISLE.0).hypot(l.z - ISLE.1)
}

fn trees(l: Land) -> f32 {
    if from_isle(l) < 60.0 {
        // Only what's placed there.
        return 0.0;
    }
    let clumps = hills(l.x, l.z, 65.0, 2, 71);
    // Thick on the hill; on the water's side only so many that you see it through them, and none
    // along the shore.
    let shore = smoothstep(840.0, 960.0, -l.z);
    let woods = if l.across > 0.0 {
        0.60
    } else {
        0.22 * (1.0 - shore)
    };
    (woods + 0.6 * clumps * (1.0 - 0.8 * shore)).clamp(0.0, 0.85)
}
