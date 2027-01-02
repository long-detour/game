//! What one make of car has for itself: its weight, its springs, its engine and its gears. What
//! they all share is in `tune.rs`.

use crate::PEAKS;

/// SI units, unless it says otherwise.
#[derive(Debug, PartialEq)]
pub struct Make {
    pub mass: f32,
    /// How high its weight sits, metres: the lower, the harder it can turn without falling over.
    pub(crate) high: f32,
    /// Against pitching, yawing and rolling.
    pub(crate) inertia: [f32; 3],

    pub(crate) spring: f32,
    pub(crate) damp_bump: f32,
    pub(crate) damp_rebound: f32,
    pub(crate) bar_front: f32,
    pub(crate) bar_rear: f32,
    pub(crate) grip_front: f32,
    pub(crate) grip_rear: f32,
    /// How far the tyres in front and at the back go sideways where they grip best, as tangents: the
    /// more at the back, the further its tail hangs out in a bend.
    pub(crate) peaks: [f32; 2],
    /// On each side, shared between the front wheel and the rear one.
    pub(crate) brake_torque: f32,
    /// On each rear wheel, the share of its grip that's left to a tyre held by it, and how much the
    /// car is kept from spinning meanwhile, and how hard the tail is thrown out, rad/s².
    pub(crate) handbrake: [f32; 4],
    pub(crate) air_drag: f32,
    /// How hard the air presses it onto the road: newtons at 1 m/s, and with the square of that.
    pub(crate) downforce: f32,
    /// How many g of turning full steering asks for, and how many more at 1 m/s for what the air
    /// gives, which goes with the square of that.
    pub(crate) steer_g: [f32; 2],
    /// How soon it answers a key: the share of full steering it gives at once, the seconds the
    /// steering takes, and how many more at 180 km/h.
    pub(crate) answers: [f32; 3],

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
    high: 0.50,
    inertia: [1300.0, 1500.0, 380.0],
    // About 1.5 Hz, soft enough to see the car lean and dive.
    spring: 25_000.0,
    damp_bump: 1900.0,
    damp_rebound: 2700.0,
    bar_front: 9_000.0,
    bar_rear: 5_000.0,
    grip_front: 1.16,
    grip_rear: 1.16,
    peaks: PEAKS,
    brake_torque: 2_300.0,
    handbrake: [1_600.0, 1.0, 0.0, 0.0],
    air_drag: 0.42,
    downforce: 0.15,
    steer_g: [1.07, 0.0],
    answers: [0.50, 0.05, 0.16],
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
    high: 0.50,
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
    peaks: PEAKS,
    brake_torque: 2_850.0,
    handbrake: [1_600.0, 1.0, 0.0, 0.0],
    air_drag: 0.60,
    downforce: 0.15,
    steer_g: [1.07, 0.0],
    answers: [0.50, 0.05, 0.16],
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

/// A closed race car on rain tyres: stiff, low and pressed onto the road by its wing.
pub static RACER: Make = Make {
    mass: 1300.0,
    high: 0.27,
    inertia: [1500.0, 1750.0, 420.0],
    // About 2.4 Hz: it hardly leans.
    spring: 74_000.0,
    damp_bump: 4200.0,
    damp_rebound: 6000.0,
    bar_front: 30_000.0,
    bar_rear: 20_000.0,
    grip_front: 3.0,
    grip_rear: 3.3,
    peaks: [0.19, 0.22],
    brake_torque: 4_500.0,
    // It slides without losing speed.
    handbrake: [300.0, 0.15, 1.7, 6.0],
    air_drag: 0.55,
    downforce: 1.6,
    steer_g: [2.25, 0.000_16],
    answers: [0.80, 0.045, 0.02],
    idle: 1_100.0,
    redline: 8_000.0,
    launch: 4_200.0,
    up: [7_700.0, 4_000.0],
    down: [4_800.0, 2_000.0],
    gears: [2.9, 2.05, 1.55, 1.20, 0.92],
    final_drive: 3.7,
    engine_inertia: 0.10,
    engine_brake: 260.0,
    curve: &[
        (0.0, 300.0),
        (1500.0, 380.0),
        (3000.0, 470.0),
        (5000.0, 560.0),
        (6500.0, 580.0),
        (7500.0, 550.0),
        (8300.0, 300.0),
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
