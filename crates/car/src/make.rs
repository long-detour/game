//! What one make of car has for itself: its weight, its springs, its engine and its gears. What
//! they all share is in `tune.rs`.

/// SI units, unless it says otherwise.
#[derive(Debug, PartialEq)]
pub struct Make {
    pub mass: f32,
    /// Against pitching, yawing and rolling.
    pub(crate) inertia: [f32; 3],

    pub(crate) spring: f32,
    pub(crate) damp_bump: f32,
    pub(crate) damp_rebound: f32,
    pub(crate) bar_front: f32,
    pub(crate) bar_rear: f32,
    pub(crate) grip_front: f32,
    pub(crate) grip_rear: f32,
    /// On each side, shared between the front wheel and the rear one.
    pub(crate) brake_torque: f32,
    pub(crate) air_drag: f32,

    /// Turns a minute: standing still, and the most there are.
    pub idle: f32,
    pub redline: f32,
    /// Where the clutch holds it with the throttle down, pulling away.
    pub(crate) launch: f32,
    /// Changes up and down here, with the throttle down and with it just touched.
    pub(crate) up: [f32; 2],
    pub(crate) down: [f32; 2],
    pub(crate) gears: [f32; 5],
    pub(crate) final_drive: f32,
    pub(crate) engine_inertia: f32,
    pub(crate) engine_brake: f32,
    /// Turns a minute, and newton metres at full throttle.
    pub(crate) curve: &'static [(f32, f32)],
}

/// Light, and happiest when it revs.
pub static COUPE: Make = Make {
    mass: 1150.0,
    inertia: [1300.0, 1500.0, 380.0],
    // About 1.5 Hz, soft enough to see the car lean and dive.
    spring: 25_000.0,
    damp_bump: 1900.0,
    damp_rebound: 2700.0,
    bar_front: 9_000.0,
    bar_rear: 5_000.0,
    grip_front: 1.16,
    grip_rear: 1.16,
    brake_torque: 2_300.0,
    air_drag: 0.42,
    idle: 900.0,
    redline: 6_800.0,
    launch: 3_200.0,
    up: [6_500.0, 3_000.0],
    down: [3_600.0, 1_500.0],
    gears: [3.3, 2.05, 1.45, 1.12, 0.90],
    final_drive: 3.9,
    engine_inertia: 0.12,
    engine_brake: 55.0,
    curve: &[
        (0.0, 140.0),
        (1000.0, 170.0),
        (2500.0, 208.0),
        (4300.0, 235.0),
        (5500.0, 226.0),
        (6500.0, 200.0),
        (7200.0, 120.0),
    ],
};

/// Heavy and soft, with a big V8 that pushes from far down and seldom changes gear.
pub static PICKUP: Make = Make {
    mass: 1450.0,
    inertia: [1950.0, 2250.0, 520.0],
    // About 1.35 Hz.
    spring: 26_000.0,
    damp_bump: 2000.0,
    damp_rebound: 2900.0,
    bar_front: 10_000.0,
    bar_rear: 3_000.0,
    grip_front: 1.15,
    // More than in front: so much push would turn a newcomer round.
    grip_rear: 1.20,
    brake_torque: 2_850.0,
    air_drag: 0.60,
    idle: 700.0,
    redline: 6_000.0,
    launch: 2_600.0,
    up: [5_700.0, 2_500.0],
    down: [2_900.0, 1_200.0],
    gears: [2.9, 1.9, 1.35, 1.0, 0.80],
    final_drive: 3.4,
    engine_inertia: 0.20,
    engine_brake: 75.0,
    curve: &[
        (0.0, 260.0),
        (700.0, 320.0),
        (1500.0, 390.0),
        (2500.0, 430.0),
        (3500.0, 440.0),
        (4500.0, 415.0),
        (5500.0, 350.0),
        (6000.0, 300.0),
        (6600.0, 150.0),
    ],
};

impl Make {
    /// How far its weight presses the springs in, standing still.
    pub(crate) fn sag(&self) -> f32 {
        self.mass * 9.81 / 4.0 / self.spring
    }

    /// Newton metres at full throttle.
    pub(crate) fn torque_at(&self, rpm: f32) -> f32 {
        let after = self.curve.iter().position(|p| p.0 > rpm);
        let i = after.unwrap_or(self.curve.len() - 1).max(1);
        let (a, b) = (self.curve[i - 1], self.curve[i]);
        a.1 + (b.1 - a.1) * ((rpm - a.0) / (b.0 - a.0)).clamp(0.0, 1.0)
    }

    /// Turns of the engine for one of the driven wheels.
    pub(crate) fn ratio(&self, gear: i32) -> f32 {
        let own = if gear < 0 {
            -crate::REVERSE
        } else {
            self.gears[(gear as usize).clamp(1, self.gears.len()) - 1]
        };
        self.final_drive * own
    }
}
