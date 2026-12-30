//! Mile 2: short to write and plain to drive. It shows how little a mile needs.

use crate::{Mile, Step::*, noise::hills};

pub fn mile() -> Mile {
    Mile::new("Mile 2", "mighty-raven-66")
        .route(&[
            Straight(250.0),
            Left {
                radius: 300.0,
                angle: 35.0,
            },
            Straight(100.0),
            Right {
                radius: 220.0,
                angle: 60.0,
            },
            Straight(120.0),
            Left {
                radius: 280.0,
                angle: 25.0,
            },
        ])
        .grades(&[(300.0, 2.0), (700.0, -2.5), (1100.0, 1.5)])
        .land(|l| l.level + 7.0 * hills(l.x, l.z, 140.0, 3, 7) + 0.03 * l.across.abs())
        .trees(|l| 0.35 * hills(l.x, l.z, 60.0, 2, 9))
}
