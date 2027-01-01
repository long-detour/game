//! Parts that swing: doors, a bonnet, a boot lid.

use glam::{Quat, Vec3};
use std::f32::consts::FRAC_PI_2;

/// What a part swings on, and what holds it shut.
#[derive(Clone, Copy, Debug)]
pub struct Hinge {
    /// A point of the axis, and which way it runs. Seen along it, opening turns to the right.
    pub at: Vec3,
    pub axis: Vec3,
    /// How far it opens, radians.
    pub opens: f32,
    /// How far the hinge's arm carries the part away from the panel beside it as it opens, metres.
    pub carries: Vec3,
    /// Where it latches.
    pub latch: Vec3,
    /// Places in the panels before and behind it, which press on it when they're folded.
    pub beside: [Vec3; 2],
    /// How much strain, in metres, springs it open, and how much tears it off: see `strained`.
    pub springs: f32,
    pub tears: f32,
    /// The middle of its weight.
    pub middle: Vec3,
}

/// How far a part is open, and how fast it swings.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Swing {
    pub angle: f32,
    pub speed: f32,
}

impl Hinge {
    /// How badly its frame is bent, in metres: how far the metal round the latch has moved against
    /// that round the hinge, and a share of how far the panels beside it are pushed against it.
    /// `moved` says for a place how far it has.
    pub fn strained(&self, moved: impl Fn(Vec3) -> Vec3) -> f32 {
        const PRESSES: f32 = 0.5;
        let hinge = moved(self.at);
        let pressed = self.beside.map(|place| {
            let towards = (self.middle - place).normalize_or(Vec3::ZERO);
            (moved(place) - hinge).dot(towards).max(0.0)
        });
        (moved(self.latch) - hinge).length() + PRESSES * pressed[0].max(pressed[1])
    }

    /// Where a point of the part is when that's open by `angle`.
    pub fn turned(&self, angle: f32, p: Vec3) -> Vec3 {
        self.at + self.carried(angle) + self.rotation(angle) * (p - self.at)
    }

    pub fn carried(&self, angle: f32) -> Vec3 {
        self.carries * angle.clamp(0.0, FRAC_PI_2).sin()
    }

    pub fn rotation(&self, angle: f32) -> Quat {
        Quat::from_axis_angle(self.axis, angle)
    }

    /// It swings freely for `dt` seconds. `felt` is what the car feels, m/s2 in its own frame:
    /// gravity and all that it's slowed, sped up and thrown about by.
    pub fn swing(&self, swing: &mut Swing, felt: Vec3, dt: f32) {
        /// How much a hinge brakes, for each second, and how hard it bounces at the end.
        const RUBS: f32 = 1.2;
        const BOUNCE: f32 = 0.35;
        let arm = self.rotation(swing.angle) * (self.middle - self.at);
        let arm = arm - self.axis * arm.dot(self.axis);
        // A sheet hung at its edge: a third more than its weight in the middle.
        let turn = arm.cross(felt).dot(self.axis) / (arm.length_squared() * 1.33).max(1e-3);
        swing.speed += turn * dt;
        swing.speed *= 1.0 - (RUBS * dt).min(1.0);
        swing.angle += swing.speed * dt;
        let within = swing.angle.clamp(0.0, self.opens);
        if within != swing.angle {
            swing.angle = within;
            swing.speed *= -BOUNCE;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The right door: hinged at its front edge.
    fn door() -> Hinge {
        Hinge {
            at: Vec3::new(0.8, 0.5, -0.5),
            axis: Vec3::Y,
            opens: 1.1,
            carries: Vec3::Z * 0.03,
            latch: Vec3::new(0.8, 0.6, 0.65),
            beside: [Vec3::new(0.8, 0.6, -1.4), Vec3::new(0.8, 0.6, 1.3)],
            springs: 0.04,
            tears: 0.2,
            middle: Vec3::new(0.8, 0.6, 0.1),
        }
    }

    #[test]
    fn a_door_opens_outwards_and_braking_throws_it_open() {
        let door = door();
        assert!(
            door.turned(0.8, door.latch).x > 1.4,
            "it opens into the car"
        );
        // What's loose in a car that brakes is thrown forward, so an open door goes on opening.
        let mut swing = Swing {
            angle: 0.2,
            speed: 0.0,
        };
        for _ in 0..240 {
            door.swing(&mut swing, Vec3::new(0.0, -9.81, -8.0), 1.0 / 120.0);
            assert!((0.0..=door.opens).contains(&swing.angle));
        }
        assert!(swing.angle > 0.9, "{swing:?}");
        for _ in 0..240 {
            door.swing(&mut swing, Vec3::new(0.0, -9.81, 8.0), 1.0 / 120.0);
        }
        assert!(swing.angle < 0.2, "speeding up shuts it: {swing:?}");
    }

    #[test]
    fn only_a_bent_frame_strains_it() {
        let door = door();
        assert!(door.strained(|_| Vec3::X * 0.3) < 1e-6);
        assert!(door.strained(|p| Vec3::Z * p.z * -0.1) > 0.1);
        // The wing before it is pushed back, or pulled away.
        let wing = |by: f32| door.strained(|p| Vec3::Z * if p.z < -1.0 { by } else { 0.0 });
        assert!(wing(0.2) > 0.09 && wing(-0.2) < 1e-6);
    }
}
