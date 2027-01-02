//! From keys to pedals and front wheels.

use crate::{
    BRAKE_DOWN, BRAKE_UP, CASTER, CASTER_FROM, Car, DRIFT_STEER, FOLLOW, Input, KEY_BUILD,
    MAX_LOCK, STEER_SLIP, STEER_TIME_ANALOG, STEER_TIME_BACK, STEP, THROTTLE_DOWN, THROTTLE_UP,
    TRACK, WHEELBASE,
};

impl Car {
    pub(crate) fn controls(&mut self, input: &Input) {
        let speed = self.speed();
        let reversing = self.gear < 0;
        let (go, stop) = if reversing {
            (input.brake, input.throttle)
        } else {
            (input.throttle, input.brake)
        };
        // Standing with no pedal pressed, it holds itself, also on a hill.
        let stop = if go < 0.05 && speed.abs() < 0.5 {
            stop.max(0.4)
        } else {
            stop
        };
        let ease = |now: &mut f32, to: f32, up: f32, down: f32| {
            let time = if to > *now { up } else { down };
            *now += (to - *now).clamp(-STEP / time, STEP / time);
        };
        ease(&mut self.throttle, go, THROTTLE_UP, THROTTLE_DOWN);
        ease(&mut self.brake, stop, BRAKE_UP, BRAKE_DOWN);

        self.steering(input);
        self.point_wheels(input);
    }

    /// A spring pulls the steering to where the keys want it: quick, no jerk, no overshoot.
    fn steering(&mut self, input: &Input) {
        let speed = self.speed();
        let [mut at_once, mut steady, more] = self.make.answers;
        // The pickup and the coupe slide as they always did.
        if input.handbrake && self.make.handbrake[3] > 0.0 {
            at_once = 1.0;
            steady = steady.min(DRIFT_STEER);
        }
        let time = if input.analog {
            STEER_TIME_ANALOG
        } else if input.steer * self.steer <= 0.0 {
            // Letting go, or changing sides.
            STEER_TIME_BACK
        } else {
            steady + more * (speed.abs() / 50.0).min(1.0)
        };
        // A key is all or nothing, so a tap steers a little and holding it steers more.
        let mut wanted = input.steer.clamp(-1.0, 1.0);
        self.held = if wanted * self.steer > 0.0 || self.held == 0.0 && wanted != 0.0 {
            self.held + STEP
        } else {
            0.0
        };
        if !input.analog {
            let fast = (speed.abs() / 20.0).min(1.0);
            let first = 1.0 + (at_once - 1.0) * fast;
            wanted *= (first + (1.0 - first) * self.held / KEY_BUILD).min(1.0);
        }
        let w = 1.0 / time;
        let pull = (wanted - self.steer) * w * w - 2.0 * w * self.steer_rate;
        self.steer_rate += pull * STEP;
        self.steer += self.steer_rate * STEP;
    }

    /// Turns the front wheels as the steering and the slide say.
    fn point_wheels(&mut self, input: &Input) {
        let speed = self.speed();
        // Full lock asks for what the tyres can give at this speed, and a bit more.
        let lock = self.full_lock();
        // When the tail comes out, the front wheels turn into the slide by themselves, as the
        // castor of a real car does when you loosen your hands.
        let slide = if speed > 4.0 { self.sideslip() } else { 0.0 };
        let caster = (slide.abs() - CASTER_FROM).max(0.0) * slide.signum() * CASTER;
        let along = if input.analog {
            0.0
        } else {
            FOLLOW * (WHEELBASE * input.bend).atan()
        };
        self.follow += (along - self.follow) * (STEP / 0.25);
        let angle = (self.steer * lock + caster + self.follow).clamp(-MAX_LOCK, MAX_LOCK);

        for (i, wheel) in self.wheels.iter_mut().enumerate() {
            wheel.steer = 0.0;
            if i < 2 {
                // The inner wheel turns more (Ackermann).
                let side = if i == 0 { -1.0 } else { 1.0 };
                let tan = angle.tan();
                wheel.steer = (tan / (1.0 - side * tan * TRACK * 0.5 / WHEELBASE)).atan();
            }
        }
    }

    /// As many g as full steering asks for at this speed.
    pub(crate) fn steer_g(&self) -> f32 {
        let [still, air] = self.make.steer_g;
        still + air * self.speed().powi(2)
    }

    /// The front wheels' angle when the steering is all the way over, at this speed.
    pub fn full_lock(&self) -> f32 {
        let v2 = self.speed().powi(2).max(1.0);
        ((WHEELBASE * self.steer_g() * 9.81 / v2).atan()
            + STEER_SLIP * (1.0 - self.speed().abs() / 120.0))
            .min(MAX_LOCK)
    }
}
