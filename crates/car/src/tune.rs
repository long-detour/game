//! The numbers that decide how every car feels. What differs from one to the next is in `make.rs`.

pub const WHEELBASE: f32 = 2.55;
pub const TRACK: f32 = 1.50;
pub const WHEEL_RADIUS: f32 = 0.32;
pub const CG_HEIGHT: f32 = 0.50;

// Springs: how far up a wheel goes before it meets the stop.
pub(crate) const BUMP_TRAVEL: f32 = 0.09;

// Tyres.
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
pub(crate) const REVERSE: f32 = 3.2;
pub(crate) const DRIVELINE: f32 = 0.90;
pub(crate) const WHEEL_INERTIA: f32 = 1.1;
pub(crate) const DIFF_LOCK: f32 = 25.0;
pub(crate) const SHIFT_TIME: f32 = 0.22;
pub(crate) const SHIFT_REST: f32 = 0.7;

// Air: half the density times area times coefficient, per kilogram-free newton.
pub(crate) const DOWNFORCE: f32 = 0.15;

// Brakes.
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
/// Holds back turning beyond what the front wheels ask for, 1/s, so that a quick turn
/// of the wheel settles at once. It leaves slides under power and on the handbrake alone.
pub(crate) const YAW_DAMP: f32 = 4.0;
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
