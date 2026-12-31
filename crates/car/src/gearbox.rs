//! The engine and its automatic gearbox.

use crate::{
    Car, ENGINE_BRAKE, ENGINE_INERTIA, FINAL_DRIVE, GEARS, IDLE, Input, LAUNCH, REDLINE, REVERSE,
    SHIFT_DOWN, SHIFT_DOWN_LAZY, SHIFT_REST, SHIFT_TIME, SHIFT_UP, SHIFT_UP_LAZY, STEP, TRACTION,
    TRACTION_FROM, TRACTION_MOST, WHEEL_RADIUS, torque_at,
};

impl Car {
    fn driven_rpm(&self) -> f32 {
        let spin = (self.wheels[2].spin + self.wheels[3].spin) * 0.5;
        spin * ratio(self.gear) * 60.0 / std::f32::consts::TAU
    }

    pub(crate) fn gearbox(&mut self, input: &Input) {
        self.since_shift += STEP;
        if self.shifting > 0.0 {
            self.shifting -= STEP;
        }
        self.pick_gear(input);
        self.rev();
    }

    fn pick_gear(&mut self, input: &Input) {
        let speed = self.speed();
        if self.gear > 0 && speed < 0.6 && input.brake > 0.1 && input.throttle < 0.1 {
            self.gear = -1;
        } else if self.gear < 0 && (speed > -0.6 && input.throttle > 0.1 && input.brake < 0.1) {
            self.gear = 1;
        } else if self.gear > 0 && self.shifting <= 0.0 {
            // By road speed, not wheel speed, so wheelspin doesn't shift.
            let road =
                |gear: i32| speed / WHEEL_RADIUS * ratio(gear) * 60.0 / std::f32::consts::TAU;
            // Not in the middle of a bend or a slide, and not between two dabs of the pedal.
            let busy = self.sideslip().abs() > 0.15 || self.felt.x.abs() > 4.0;
            self.eased = if self.throttle > 0.2 {
                0.0
            } else {
                self.eased + STEP
            };
            let waiting = self.eased > 0.0 && self.eased < 1.5;
            let up_at = SHIFT_UP_LAZY + (SHIFT_UP - SHIFT_UP_LAZY) * self.throttle;
            let down_at =
                SHIFT_DOWN_LAZY + (SHIFT_DOWN - SHIFT_DOWN_LAZY) * self.throttle.max(self.brake);
            let settled = self.since_shift > SHIFT_REST;
            if self.gear < GEARS.len() as i32
                && road(self.gear) > up_at
                && (settled && !busy && !waiting && self.brake < 0.1 || road(self.gear) > REDLINE)
            {
                self.shift(self.gear + 1, SHIFT_TIME);
            } else if self.gear > 1
                && settled
                && road(self.gear) < down_at
                && road(self.gear - 1) < SHIFT_UP * 0.93
            {
                self.shift(self.gear - 1, SHIFT_TIME * 0.8);
            }
        }
    }

    /// The engine: tied to the wheels, or revving freely while the clutch is open.
    fn rev(&mut self) {
        if self.water.drowned() {
            self.rpm *= 1.0 - STEP / 0.25;
            return;
        }
        let wheels = self.driven_rpm().max(0.0);
        let (to, time) = if self.shifting > 0.0 {
            (wheels.max(IDLE), 0.07)
        } else {
            // Pulling away, the clutch slips.
            let slipping = IDLE + self.throttle * (LAUNCH - IDLE);
            (wheels.max(slipping), 0.035)
        };
        self.rpm += (to - self.rpm) * (STEP / time);
        self.rpm = self.rpm.clamp(IDLE * 0.9, REDLINE + 200.0);
    }

    fn shift(&mut self, gear: i32, time: f32) {
        self.gear = gear;
        self.shifting = time;
        self.since_shift = 0.0;
    }

    /// At the crankshaft.
    pub(crate) fn engine_torque(&self) -> f32 {
        if self.shifting > 0.0 || self.water.drowned() {
            return 0.0;
        }
        let wheels = self.driven_rpm();
        let pull = torque_at(self.rpm) * self.throttle;
        // Spinning wheels get a little less, as a careful right foot would.
        let spin = self.wheels[2].slip.max(self.wheels[3].slip);
        let care = 1.0 - ((spin - TRACTION_FROM) * TRACTION).clamp(0.0, TRACTION_MOST);
        let limiter = if wheels > REDLINE { 0.0 } else { 1.0 };
        let coast = if wheels > IDLE {
            (1.0 - self.throttle) * ENGINE_BRAKE * (self.rpm / REDLINE)
        } else {
            0.0
        };
        pull * care * limiter - coast
    }

    /// The engine's own weight as the driven wheels feel it, each.
    pub(crate) fn engine_inertia(&self) -> f32 {
        if self.shifting > 0.0 {
            0.0
        } else {
            0.5 * ENGINE_INERTIA * ratio(self.gear).powi(2)
        }
    }
}

pub(crate) fn ratio(gear: i32) -> f32 {
    FINAL_DRIVE
        * if gear < 0 {
            -REVERSE
        } else {
            GEARS[(gear as usize).clamp(1, GEARS.len()) - 1]
        }
}
