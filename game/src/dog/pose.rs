//! How the dog holds itself: standing, on the move, sitting, and with its head out of the window.

use super::body::*;
use bevy::prelude::*;
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// Metres the hips are lower or higher than when standing.
    pub lift: f32,
    pub turns: [Quat; JOINTS],
    /// In the car, where only its front is seen: the legs would go through the floor.
    pub legless: bool,
}

fn x(angle: f32) -> Quat {
    Quat::from_rotation_x(angle)
}

impl Default for Pose {
    fn default() -> Self {
        Self {
            lift: 0.0,
            turns: [Quat::IDENTITY; JOINTS],
            legless: false,
        }
    }
}

impl Pose {
    pub fn towards(&self, to: &Self, share: f32) -> Self {
        Self {
            lift: self.lift.lerp(to.lift, share),
            turns: std::array::from_fn(|i| self.turns[i].slerp(to.turns[i], share)),
            legless: to.legless,
        }
    }

    /// `stride` goes up by one with every four feet; `fast` is metres a second. It walks and trots
    /// with one foot in front and the other behind together, and gallops with both.
    pub fn moves(stride: f32, fast: f32) -> Self {
        let mut pose = Self::default();
        let gallops = ((fast - 4.2) / 1.6).clamp(0.0, 1.0);
        let swing = (0.22 + 0.10 * fast).min(0.72);
        let bend = (0.5 + 0.16 * fast).min(1.3);
        for i in 0..2 {
            let other = i as f32 * 0.5;
            let front = (stride + other.lerp(0.10 * i as f32, gallops)) * TAU;
            let rear = (stride + (0.5 - other).lerp(0.5 + 0.10 * i as f32, gallops)) * TAU;
            let lifts = front.cos().max(0.0) * bend;
            pose.turns[ARM[i]] = x(front.sin() * swing + 0.25 * lifts);
            pose.turns[FOREARM[i]] = x(-lifts);
            let lifts = rear.cos().max(0.0) * bend;
            pose.turns[THIGH[i]] = x(rear.sin() * swing + 0.30 * lifts);
            pose.turns[SHANK[i]] = x(-0.8 * lifts);
            pose.turns[PAW[i]] = x(0.7 * lifts);
        }
        // At a gallop the back bends and stretches, and all of it rocks.
        let beat = (stride * TAU).sin();
        pose.turns[CHEST] = x(0.16 * beat * gallops);
        pose.turns[HIPS] = x(-0.10 * beat * gallops);
        pose.lift = 0.012 * (2.0 * stride * TAU).cos() * (1.0 - gallops)
            + 0.05 * (stride * TAU).cos() * gallops
            + 0.015 * gallops
            - 0.015;
        let down = -0.10 - 0.25 * gallops;
        pose.turns[NECK] = x(down);
        pose.turns[HEAD] = x(-down * 0.8);
        pose
    }

    pub fn sits() -> Self {
        let mut pose = Self {
            lift: -0.365,
            ..Self::default()
        };
        const LEANS: f32 = 0.86;
        pose.turns[HIPS] = x(LEANS);
        for (i, out) in [-1.0, 1.0].into_iter().enumerate() {
            pose.turns[ARM[i]] = x(-LEANS);
            pose.turns[THIGH[i]] = Quat::from_rotation_y(-0.28 * out) * x(0.26);
            pose.turns[SHANK[i]] = x(-1.65);
            pose.turns[PAW[i]] = x(1.94);
        }
        pose.turns[NECK] = x(-0.35);
        pose.turns[HEAD] = x(-0.41);
        pose.turns[TAIL[0]] = x(-0.62);
        pose
    }

    /// On the back seat.
    pub fn rides() -> Self {
        Self {
            legless: true,
            ..Self::sits()
        }
    }

    /// Its neck forward, by so many radians, and its nose where it was.
    pub fn stretches(mut self, by: f32) -> Self {
        self.turns[NECK] = x(-by) * self.turns[NECK];
        self.turns[HEAD] = x(by) * self.turns[HEAD];
        self
    }

    /// So far to its left, and up, radians.
    pub fn look(mut self, left: f32, up: f32) -> Self {
        let (left, up) = (left.clamp(-1.3, 1.3), up.clamp(-0.7, 0.8));
        self.turns[NECK] = Quat::from_rotation_y(left * 0.4) * self.turns[NECK];
        self.turns[HEAD] = Quat::from_rotation_y(left * 0.6) * x(up) * self.turns[HEAD];
        self
    }

    /// The tail up by `up`, and from side to side, `glad` 0 to 1.
    pub fn wags(mut self, clock: f32, glad: f32, up: f32) -> Self {
        let sway = (clock * 15.0).sin() * 0.65 * glad;
        self.turns[TAIL[0]] = Quat::from_rotation_y(sway) * x(up) * self.turns[TAIL[0]];
        self.turns[TAIL[1]] = Quat::from_rotation_y(sway * 0.8) * x(up * 0.5);
        // All the rest goes with it.
        self.turns[HIPS] *= Quat::from_rotation_y(sway * 0.07);
        self
    }

    /// With its mouth open, 0 to 1, and out of breath.
    pub fn pants(mut self, clock: f32, open: f32) -> Self {
        self.turns[JAW] = x(-open * (0.34 + 0.05 * (clock * 19.0).sin()));
        self
    }

    /// Its ears back, 0 to 1, and in the wind, which is the same.
    pub fn ears(mut self, clock: f32, back: f32, wind: f32) -> Self {
        for (i, out) in [-1.0f32, 1.0].into_iter().enumerate() {
            let flaps =
                ((clock * 23.0 + i as f32 * 2.0).sin() + (clock * 37.0).sin()) * 0.16 * wind;
            self.turns[EAR[i]] =
                x(-0.95 * back - flaps) * Quat::from_rotation_z(-0.25 * out * back + flaps * 0.6);
        }
        self
    }

    /// Where joint `i` is, from the one it hangs on.
    pub fn joint(&self, i: usize) -> Transform {
        let (on, at) = REST[i];
        let at = if i == HIPS {
            at + Vec3::Y * self.lift
        } else {
            at - REST[on].1
        };
        let gone = self.legless && (ARM.contains(&i) || THIGH.contains(&i) || i == TAIL[0]);
        Transform::from_translation(at)
            .with_rotation(self.turns[i])
            .with_scale(Vec3::splat(if gone { 0.01 } else { 1.0 }))
    }

    /// Where a point of a joint is in the whole dog.
    #[cfg(test)]
    pub fn at(&self, i: usize, p: Vec3) -> Vec3 {
        let mut p = self.joint(i).transform_point(p - REST[i].1);
        let mut i = i;
        while i != HIPS {
            i = REST[i].0;
            p = self.joint(i).transform_point(p);
        }
        p
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_paws_are_on_the_ground() {
        let paws = |pose: &Pose| {
            let front = FOREARM.map(|i| pose.at(i, REST[i].1.with_y(0.0)).y);
            let rear = PAW.map(|i| pose.at(i, REST[i].1.with_y(0.0)).y);
            [front, rear]
        };
        for y in paws(&Pose::sits()).as_flattened() {
            assert!(
                (-0.03..0.03).contains(y),
                "sitting, its paws: {:?}",
                paws(&Pose::sits())
            );
        }
        for (fast, high) in [(1.2, 0.03), (3.0, 0.05), (7.0, 0.16)] {
            for t in 0..20 {
                let all = paws(&Pose::moves(t as f32 / 20.0, fast));
                let low = all.as_flattened().iter().fold(9.0f32, |a, b| a.min(*b));
                assert!((-0.06..high).contains(&low), "at {fast} m/s, {t}: {low} m");
            }
        }
    }
}
