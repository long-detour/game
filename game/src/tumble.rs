//! Loose things that fly, tumble and come to rest: bumpers and cones.

use bevy::prelude::*;
use car::Ground;

/// Where a thing touches the ground, around its middle.
pub struct Shape<'a> {
    pub corners: &'a [Vec3],
    /// How far it reaches past its corners, in metres.
    pub thick: f32,
    /// How hard it is to turn, for a mass of 1.
    pub inertia: f32,
    /// How much of its speed the air takes, for each metre.
    pub air: f32,
    /// How fast it may turn, rad/s.
    pub spins: f32,
}

/// How a loose thing moves.
#[derive(Clone, Copy, Debug, Default)]
pub struct Body {
    pub vel: Vec3,
    pub ang: Vec3,
    /// Seconds it has lain still.
    pub still: f32,
}

impl Body {
    /// It lies there, and costs nothing until something hits it.
    pub fn rests(&self) -> bool {
        self.still > 0.5
    }

    /// Moves it on by a frame of `dt` seconds.
    pub fn pass(&mut self, at: &mut Transform, shape: &Shape, ground: &impl Ground, dt: f32) {
        let dt = dt.min(0.1);
        let steps = (dt * 120.0).ceil().max(1.0);
        for _ in 0..steps as usize {
            self.step(at, shape, ground, dt / steps);
        }
    }

    fn step(&mut self, at: &mut Transform, shape: &Shape, ground: &impl Ground, dt: f32) {
        self.vel.y -= 9.81 * dt;
        self.vel *= 1.0 - (shape.air * self.vel.length() * dt).min(0.5);
        let mut touches = false;
        for &local in shape.corners {
            let arm = at.rotation * local;
            let point = at.translation + arm;
            let under = ground.at(point.x, point.z);
            let depth = under.height + shape.thick - point.y;
            if depth > 0.0 {
                touches = true;
                at.translation += under.normal * depth * 0.4;
                self.land(arm, under.normal, shape.inertia);
            }
        }
        if touches {
            self.ang *= 1.0 - 1.5 * dt;
        }
        self.ang = self.ang.clamp_length_max(shape.spins);
        at.translation += self.vel * dt;
        at.rotation = (Quat::from_scaled_axis(self.ang * dt) * at.rotation).normalize();
        // Something round rocks: for a moment it touches nothing, and lies still all the same.
        if (touches || self.still > 0.0)
            && self.vel.length_squared() < 0.09
            && self.ang.length_squared() < 0.25
        {
            self.still += dt;
        } else {
            self.still = 0.0;
        }
    }

    /// The ground pushes back at the end of `arm`, and rubs.
    fn land(&mut self, arm: Vec3, out: Vec3, inertia: f32) {
        let v = self.vel + self.ang.cross(arm);
        let into = -v.dot(out);
        if into <= 0.0 {
            return;
        }
        let yields = |axis: Vec3| 1.0 + arm.cross(axis).length_squared() / inertia;
        let bounce = if into > 1.0 { 1.3 } else { 1.0 };
        let hit = into * bounce / yields(out);
        let along = v + out * into;
        let slide = along.length();
        let mut push = out * hit;
        if slide > 0.01 {
            let axis = -along / slide;
            push += axis * (hit * 0.45).min(slide / yields(axis));
        }
        self.vel += push;
        self.ang += arm.cross(push) / inertia;
    }
}

/// Level ground, for tests.
#[cfg(test)]
pub struct Flat;

#[cfg(test)]
impl Ground for Flat {
    fn at(&self, _: f32, _: f32) -> car::Hit {
        car::Hit::asphalt(0.0, Vec3::Y)
    }
}
