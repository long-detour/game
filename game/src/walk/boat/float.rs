//! How a rowing boat goes: a pull at the oars, a long glide, and the shore stops it. Nothing here draws.

use crate::walk::legs::Wish;
use bevy::math::{Quat, Vec2, Vec3, Vec3Swizzles};

/// Seconds for one stroke, and which part of it the blades are in the water.
const STROKE: f32 = 2.1;
const PULL: f32 = 0.45;
/// How hard a pull is, and what the water takes of the speed each second.
const PUSH: f32 = 3.6;
const DRAG: f32 = 0.35;
/// The same for turning.
const TURN: f32 = 0.95;
const STEADY: f32 = 1.3;
/// So deep the water has to be under the boat, metres.
const DRAUGHT: f32 = 0.18;
/// Where it would touch the ground first: right, and ahead.
const TOUCHES: [Vec2; 5] = [
    Vec2::new(0.0, 1.6),
    Vec2::new(0.5, 0.4),
    Vec2::new(-0.5, 0.4),
    Vec2::new(0.4, -1.4),
    Vec2::new(-0.4, -1.4),
];

#[derive(Clone, Copy, Default, Debug)]
pub struct Float {
    /// Its middle, on the water.
    pub at: Vec3,
    /// To the left of -Z, radians.
    pub yaw: f32,
    /// Metres a second ahead, and radians a second to the left.
    pub speed: f32,
    spin: f32,
    /// How far through the stroke, 0 to 1.
    stroke: f32,
    /// What the left and the right oar do: 1 pulls ahead, -1 back.
    oars: [f32; 2],
    clock: f32,
    /// How it's carried along by whatever ran into it, m/s.
    drift: Vec2,
    /// How each oar lies: how far its blade is ahead, and how far down, in radians.
    pub lies: [Vec2; 2],
}

impl Float {
    pub fn new(at: Vec3, yaw: f32) -> Self {
        Self {
            at,
            yaw,
            ..Default::default()
        }
    }

    pub fn ahead(&self) -> Vec3 {
        Quat::from_rotation_y(self.yaw) * Vec3::NEG_Z
    }

    /// Rows for `dt` seconds where the water is `depth` deep. When the blades go in, says how hard.
    pub fn step(&mut self, dt: f32, wish: Wish, depth: impl Fn(Vec3) -> f32) -> Option<f32> {
        self.clock += dt;
        let to = wish.to.clamp(Vec2::NEG_ONE, Vec2::ONE);
        let wanted = [to.y + to.x, to.y - to.x].map(|oar: f32| oar.clamp(-1.0, 1.0));
        let rows = wanted.iter().any(|oar| oar.abs() > 0.1);
        let mut dips = None;
        // A stroke that's begun is finished; the hands change their mind between two.
        if self.stroke > 0.0 || rows {
            if self.stroke == 0.0 {
                self.oars = wanted;
                dips = Some(wanted[0].abs().max(wanted[1].abs()));
            }
            self.stroke += dt / STROKE;
            if self.stroke >= 1.0 {
                self.stroke = 0.0;
            }
        }
        let [left, right] = self.oars;
        let pull = if self.stroke < PULL {
            (self.stroke / PULL * std::f32::consts::PI).sin()
        } else {
            0.0
        };
        self.speed += (pull * PUSH * (left + right) * 0.5 - DRAG * self.speed) * dt;
        self.spin += (pull * TURN * (right - left) - STEADY * self.spin) * dt;
        let mut next = *self;
        next.yaw += self.spin * dt;
        next.at += next.ahead() * self.speed * dt;
        next.at += Vec3::new(self.drift.x, 0.0, self.drift.y) * dt;
        next.drift *= 1.0 - (0.7 * dt).min(1.0);
        // Aground it only goes where it's deeper.
        let least = |boat: &Self| {
            let turn = Quat::from_rotation_y(boat.yaw);
            TOUCHES
                .map(|p| depth(boat.at + turn * Vec3::new(p.x, 0.0, -p.y)))
                .into_iter()
                .fold(f32::MAX, f32::min)
        };
        let after = least(&next);
        if after > DRAUGHT || after > least(self) {
            *self = next;
        } else {
            self.speed *= 0.2;
            self.spin *= 0.2;
            self.drift *= 0.2;
        }
        // From rest to the first stroke and back without a jump.
        for side in 0..2 {
            let to = self.oar(side) - self.lies[side];
            self.lies[side] += to * (1.0 - (-dt / 0.06).exp());
        }
        dips
    }

    /// Something this fast runs into it from there: it's pushed away, and turns.
    pub fn shoved(&mut self, by: Vec3, going: Vec3) {
        let away = (self.at - by).with_y(0.0).normalize_or(Vec3::X);
        let going = going.with_y(0.0);
        // Faster than what hits it, or it would be hit again at once.
        let to = going * 0.8 + away * (0.6 + 0.4 * going.length());
        if to.xz().dot(away.xz()) > self.drift.dot(away.xz()) {
            self.drift = to.xz();
            self.spin += self.ahead().cross(to).y.clamp(-3.0, 3.0) * 0.25;
        }
    }

    /// Where it's drawn: it rocks a little, more while somebody rows, and most when a wave comes
    /// that `lifts` it so high and slopes like this.
    pub fn pose(&self, (lifts, slope): (f32, Vec2)) -> (Vec3, Quat) {
        let t = self.clock;
        let up = 0.012 * (t * 1.3).sin() + 0.007 * (t * 2.1 + 1.0).sin();
        let roll = 0.011 * (t * 1.1 + 2.0).sin()
            + 0.02 * self.spin
            + slope.dot(self.ahead().cross(Vec3::Y).xz());
        let nose = 0.007 * (t * 0.9).sin()
            + 0.006 * (self.stroke * std::f32::consts::TAU).sin()
            + slope.dot(self.ahead().xz());
        let turn = Quat::from_rotation_y(self.yaw)
            * Quat::from_rotation_x(nose)
            * Quat::from_rotation_z(roll);
        (self.at + Vec3::Y * (up + lifts), turn)
    }

    /// Where an oar is to be, 0 the left.
    fn oar(&self, side: usize) -> Vec2 {
        let pulls = self.oars[side];
        if self.stroke == 0.0 || pulls.abs() < 0.1 {
            return Vec2::new(0.5, -0.03);
        }
        let ease = |t: f32| t * t * (3.0 - 2.0 * t);
        let (swing, down) = if self.stroke < PULL {
            let t = self.stroke / PULL;
            // In at once, and out at the end.
            let deep = (t / 0.12).min((1.0 - t) / 0.12).min(1.0);
            (0.62 - 1.24 * ease(t), -0.03 + 0.31 * deep)
        } else {
            let t = (self.stroke - PULL) / (1.0 - PULL);
            (
                -0.62 + 1.24 * ease(t),
                -0.03 - 0.05 * (t * std::f32::consts::PI).sin(),
            )
        };
        Vec2::new(swing * pulls.signum(), down)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn row(boat: &mut Float, seconds: f32, to: Vec2, depth: impl Fn(Vec3) -> f32) -> u32 {
        let wish = Wish {
            to,
            ..Default::default()
        };
        (0..(seconds / DT) as u32)
            .map(|_| u32::from(boat.step(DT, wish, &depth).is_some()))
            .sum()
    }

    #[test]
    fn rows_glides_and_turns() {
        let mut boat = Float::default();
        let dips = row(&mut boat, 21.0, Vec2::Y, |_| 5.0);
        assert!((9..=11).contains(&dips), "{dips} strokes");
        assert!((2.0..3.6).contains(&boat.speed), "{} m/s", boat.speed);
        assert!(boat.at.z < -35.0 && boat.at.x.abs() < 0.01);
        let from = boat.at.z;
        row(&mut boat, 6.0, Vec2::ZERO, |_| 5.0);
        assert!(boat.speed > 0.1 && from - boat.at.z > 4.0, "it glides on");
        let before = boat.yaw;
        row(&mut boat, 6.0, Vec2::X, |_| 5.0);
        let right = before - boat.yaw;
        assert!((0.8..4.0).contains(&right), "{right} rad to the right");
    }

    #[test]
    fn a_wave_rocks_it_and_a_car_shoves_it() {
        let mut boat = Float::default();
        // Up ahead, and up on the right.
        let (at, turned) = boat.pose((0.1, Vec2::new(0.2, -0.3)));
        assert!(at.y > 0.07);
        assert!((turned * Vec3::NEG_Z).y > 0.2 && (turned * Vec3::X).y > 0.1);
        for _ in 0..3 {
            boat.shoved(Vec3::new(-2.0, 0.0, 0.0), Vec3::X * 4.0);
        }
        row(&mut boat, 12.0, Vec2::ZERO, |_| 5.0);
        assert!((3.0..12.0).contains(&boat.at.x), "{} m", boat.at.x);
        assert!(boat.drift.length() < 0.1);
    }

    #[test]
    fn the_shore_stops_it_and_lets_it_go() {
        // Deep at -Z, dry from z = 10 on.
        let beach = |p: Vec3| (10.0 - p.z) * 0.1;
        let mut boat = Float {
            yaw: std::f32::consts::PI,
            ..Default::default()
        };
        row(&mut boat, 40.0, Vec2::Y, beach);
        assert!((5.0..8.3).contains(&boat.at.z), "stopped at {}", boat.at.z);
        row(&mut boat, 20.0, Vec2::NEG_Y, beach);
        assert!(boat.at.z < 0.0, "stuck at {}", boat.at.z);
    }
}
