//! Every number that decides how the car feels.

pub const MASS: f32 = 1150.0;
pub const WHEELBASE: f32 = 2.55;
pub const TRACK: f32 = 1.50;
pub const WHEEL_RADIUS: f32 = 0.32;
pub const CG_HEIGHT: f32 = 0.50;
pub(crate) const PITCH_INERTIA: f32 = 1300.0;
pub(crate) const YAW_INERTIA: f32 = 1500.0;
pub(crate) const ROLL_INERTIA: f32 = 380.0;

// Springs: about 1.5 Hz, soft enough to see the car lean and dive.
pub(crate) const SPRING: f32 = 25_000.0;
pub(crate) const STATIC_SAG: f32 = MASS * 9.81 / 4.0 / SPRING;
pub(crate) const BUMP_TRAVEL: f32 = 0.09;
pub(crate) const DAMP_BUMP: f32 = 1900.0;
pub(crate) const DAMP_REBOUND: f32 = 2700.0;
pub(crate) const BAR_FRONT: f32 = 9_000.0;
pub(crate) const BAR_REAR: f32 = 5_000.0;

// Tyres.
pub(crate) const GRIP_FRONT: f32 = 1.16;
pub(crate) const GRIP_REAR: f32 = 1.16;
pub(crate) const PEAK_SLIP: f32 = 0.10;
/// As tangents: about 7 and 5.5 degrees. The rear answers sooner, which keeps it calm.
pub(crate) const PEAK_ANGLE_FRONT: f32 = 0.123;
pub(crate) const PEAK_ANGLE_REAR: f32 = 0.095;
pub(crate) const SLIDING_GRIP: f32 = 0.80;
/// The share of its grip on the road that a tyre full of soil has lost.
pub(crate) const SOIL_COSTS: f32 = 0.18;
/// Metres off the road until most of what will stick does, and on it until most has come off.
pub(crate) const SOILED_IN: f32 = 6.0;
pub(crate) const CLEAN_IN: f32 = 20.0;
pub(crate) const LOAD_SENSITIVITY: f32 = 0.10;
pub(crate) const ROLLING: f32 = 0.012;
/// Below this speed (m/s) slip is measured against this speed.
pub(crate) const SLOW: f32 = 2.0;

// Engine and gears.
pub const IDLE: f32 = 900.0;
pub const REDLINE: f32 = 6_800.0;
pub(crate) const GEARS: [f32; 5] = [3.3, 2.05, 1.45, 1.12, 0.90];
pub(crate) const REVERSE: f32 = 3.2;
pub(crate) const FINAL_DRIVE: f32 = 3.9;
pub(crate) const DRIVELINE: f32 = 0.90;
pub(crate) const LAUNCH: f32 = 3_200.0;
pub(crate) const ENGINE_INERTIA: f32 = 0.12;
pub(crate) const WHEEL_INERTIA: f32 = 1.1;
pub(crate) const ENGINE_BRAKE: f32 = 55.0;
pub(crate) const DIFF_LOCK: f32 = 25.0;
pub(crate) const SHIFT_TIME: f32 = 0.22;
pub(crate) const SHIFT_REST: f32 = 0.7;
pub(crate) const SHIFT_UP: f32 = 6_500.0;
pub(crate) const SHIFT_UP_LAZY: f32 = 3_000.0;
pub(crate) const SHIFT_DOWN: f32 = 3_600.0;
pub(crate) const SHIFT_DOWN_LAZY: f32 = 1_500.0;

/// Newton metres at full throttle.
pub(crate) fn torque_at(rpm: f32) -> f32 {
    const CURVE: [(f32, f32); 7] = [
        (0.0, 140.0),
        (1000.0, 170.0),
        (2500.0, 208.0),
        (4300.0, 235.0),
        (5500.0, 226.0),
        (6500.0, 200.0),
        (7200.0, 120.0),
    ];
    let i = CURVE
        .iter()
        .rposition(|p| p.0 <= rpm)
        .unwrap_or(0)
        .min(CURVE.len() - 2);
    let (a, b) = (CURVE[i], CURVE[i + 1]);
    a.1 + (b.1 - a.1) * ((rpm - a.0) / (b.0 - a.0)).clamp(0.0, 1.0)
}

// Air: half the density times area times coefficient, per kilogram-free newton.
pub(crate) const AIR_DRAG: f32 = 0.42;
pub(crate) const DOWNFORCE: f32 = 0.15;

// Brakes.
pub(crate) const BRAKE_TORQUE: f32 = 4_600.0 / 2.0;
pub(crate) const BRAKE_FRONT: f32 = 0.62;
pub(crate) const HANDBRAKE_TORQUE: f32 = 1_600.0;

// Pedals: seconds from none to full.
pub(crate) const THROTTLE_UP: f32 = 0.16;
pub(crate) const THROTTLE_DOWN: f32 = 0.10;
pub(crate) const BRAKE_UP: f32 = 0.14;
pub(crate) const BRAKE_DOWN: f32 = 0.08;

// Steering.
pub(crate) const MAX_LOCK: f32 = 0.58;
/// Full keyboard lock asks for this many g of turning...
pub(crate) const STEER_G: f32 = 1.07;
/// ...plus this much slip of the front tyres.
pub(crate) const STEER_SLIP: f32 = 0.045;
/// The share of full steering a key gives at once, and the seconds held until it gives all.
pub(crate) const KEY_FIRST: f32 = 0.35;
pub(crate) const KEY_BUILD: f32 = 0.5;
/// The share of the road's own bend the wheel takes by itself, with keys.
pub(crate) const FOLLOW: f32 = 0.55;
pub(crate) const STEER_TIME: f32 = 0.075;
/// Added at 180 km/h.
pub(crate) const STEER_TIME_SPEED: f32 = 0.12;
pub(crate) const STEER_TIME_BACK: f32 = 0.06;
pub(crate) const STEER_TIME_ANALOG: f32 = 0.03;

// Help.
/// Holds back turning beyond what the front wheels ask for, N m per rad/s, so that a quick turn
/// of the wheel settles at once. It leaves slides under power and on the handbrake alone.
pub(crate) const YAW_DAMP: f32 = 6_000.0;
/// Sideslip, in radians, from which the front wheels follow the slide by themselves.
pub(crate) const CASTER_FROM: f32 = 0.05;
pub(crate) const CASTER: f32 = 0.75;
/// Sideslip from which the car is gently kept from spinning.
pub(crate) const CATCH_FROM: f32 = 0.20;
pub(crate) const CATCH: f32 = 9.0;
pub(crate) const CATCH_DAMP: f32 = 2.5;
pub(crate) const TRACTION_FROM: f32 = 2.0;
pub(crate) const TRACTION: f32 = 0.5;
pub(crate) const TRACTION_MOST: f32 = 0.6;

// The body, for hitting things: balls in the model's frame.
pub(crate) const BODY_RADIUS: f32 = 0.35;
pub(crate) const BODY_BALLS: [(f32, f32, f32); 9] = [
    (-0.50, 0.58, -1.72),
    (0.50, 0.58, -1.72),
    (-0.50, 0.58, 1.72),
    (0.50, 0.58, 1.72),
    (-0.50, 0.58, 0.0),
    (0.50, 0.58, 0.0),
    (0.0, 0.58, -1.75),
    (-0.35, 0.95, 0.2),
    (0.35, 0.95, 0.2),
];

/// Half the body, for cars that meet, and points round its edge as parts of that.
/// The body's underside, above the ground.
pub(crate) const BODY_FLOOR: f32 = 0.20;
pub(crate) const HALF_WIDTH: f32 = 0.86;
pub(crate) const HALF_LENGTH: f32 = 2.08;
pub(crate) const EDGE: [(f32, f32); 12] = [
    (-0.93, -0.97),
    (0.0, -1.0),
    (0.93, -0.97),
    (-0.93, 0.97),
    (0.0, 1.0),
    (0.93, 0.97),
    (-1.0, -0.55),
    (1.0, -0.55),
    (-1.0, 0.0),
    (1.0, 0.0),
    (-1.0, 0.55),
    (1.0, 0.55),
];
