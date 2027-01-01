use crate::{Car, Input, WHEELBASE};
use glam::Vec3;

/// A plain driver, for robots and tests: steers at `target` (a point some way down the road)
/// and holds `speed` in m/s.
pub fn follow(car: &Car, target: Vec3, speed: f32) -> Input {
    let to = car.rot.inverse() * (target - car.pos);
    let distance2 = (to.x * to.x + to.z * to.z).max(1.0);
    // The circle through the car and the target.
    let wanted = (WHEELBASE * 2.0 * to.x / distance2).atan();
    let v = car.speed();
    let lock = car.full_lock();
    let off = speed - v;
    Input {
        steer: (wanted / lock * (1.0 + v * v * 0.0012)).clamp(-1.0, 1.0),
        throttle: (off * 0.4 + 0.15).clamp(0.0, 1.0),
        brake: if off < -1.0 {
            (-off * 0.2).clamp(0.0, 1.0)
        } else {
            0.0
        },
        handbrake: false,
        boost: false,
        analog: true,
        bend: 0.0,
    }
}
