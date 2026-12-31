//! Hitting things: rails, trees, the ground and other cars.

use crate::{
    BODY_BALLS, BODY_RADIUS, CG_HEIGHT, Car, EDGE, Ground, HALF_LENGTH, HALF_WIDTH, Knock, MASS,
    PITCH_INERTIA, ROLL_INERTIA, YAW_INERTIA,
};
use glam::Vec3;

/// Two cars that touch push each other apart: each loses what the other gains.
pub fn bump(a: &mut Car, b: &mut Car) {
    if a.pos.distance_squared(b.pos) > 5.0 * 5.0 {
        return;
    }
    // Points round one car's edge, in the other. `out` pushes `a` away from `b`.
    let mut deepest: Option<(Vec3, Vec3, f32)> = None;
    let mut look = |edge: &Car, body: &Car, sign: f32| {
        for (x, z) in EDGE {
            let local = Vec3::new(x * HALF_WIDTH, 0.10, z * HALF_LENGTH);
            let point = edge.pos + edge.rot * local;
            if let Some((out, depth)) = body.inside(point)
                && deepest.is_none_or(|d| d.2 < depth)
            {
                deepest = Some((point, out * sign, depth));
            }
        }
    };
    look(a, b, 1.0);
    look(b, a, -1.0);
    let Some((point, out, depth)) = deepest else {
        return;
    };
    a.pos += out * depth * 0.3;
    b.pos -= out * depth * 0.3;
    let (arm_a, arm_b) = (point - a.pos, point - b.pos);
    let v = a.vel + a.ang.cross(arm_a) - b.vel - b.ang.cross(arm_b);
    let into = -v.dot(out);
    if into <= 0.0 {
        return;
    }
    let hit = into * 1.15 / (a.yields(arm_a, out) + b.yields(arm_b, out));
    let along = v + out * into;
    let slide = along.length();
    let mut push = out * hit;
    if slide > 0.01 {
        let axis = -along / slide;
        push += axis * (hit * 0.3).min(slide / (a.yields(arm_a, axis) + b.yields(arm_b, axis)));
    }
    a.kick(arm_a, push);
    b.kick(arm_b, -push);
    // Each takes half of the blow.
    a.struck(arm_a, out, into * 0.6);
    b.struck(arm_b, -out, into * 0.6);
}

impl Car {
    pub(crate) fn collide(&mut self, ground: &impl Ground) {
        // Five balls along each side and end stand for the body.
        for (x, y, z) in BODY_BALLS {
            let arm = self.rot * Vec3::new(x, y - CG_HEIGHT, z);
            let centre = self.pos + arm;
            let under = ground.at(centre.x, centre.z);
            let depth = (under.height - centre.y) * under.normal.y + BODY_RADIUS;
            if depth > 0.0 {
                self.push(arm - under.normal * BODY_RADIUS, under.normal, depth, 0.5);
            }
            if let Some((out, depth)) = ground.solid(centre, BODY_RADIUS) {
                self.push(arm - out * BODY_RADIUS, out, depth, 0.25);
            }
        }
    }

    /// Takes the speed into something away, with a little friction, and moves out of it.
    fn push(&mut self, arm: Vec3, out: Vec3, depth: f32, friction: f32) {
        self.pos += out * depth * 0.5;
        let v = self.vel + self.ang.cross(arm);
        let into = -v.dot(out);
        if into <= 0.0 {
            return;
        }
        let hit = into * 1.1 / self.yields(arm, out);
        self.kick(arm, out * hit);
        let along = v + out * into;
        let slide = along.length();
        if slide > 0.01 {
            let axis = -along / slide;
            let rub = (hit * friction).min(slide / self.yields(arm, axis));
            self.kick(arm, axis * rub);
        }
        self.struck(arm, out, into);
    }

    /// How fast a push of one newton second makes that spot go its way.
    fn yields(&self, arm: Vec3, axis: Vec3) -> f32 {
        let t = self.rot.inverse() * arm.cross(axis);
        let inertia = Vec3::new(PITCH_INERTIA, YAW_INERTIA, ROLL_INERTIA);
        1.0 / MASS + (t * t / inertia).element_sum()
    }

    fn kick(&mut self, arm: Vec3, push: Vec3) {
        let t = self.rot.inverse() * arm.cross(push);
        let inertia = Vec3::new(PITCH_INERTIA, YAW_INERTIA, ROLL_INERTIA);
        self.vel += push / MASS;
        self.ang += self.rot * (t / inertia);
    }

    fn struck(&mut self, arm: Vec3, out: Vec3, speed: f32) {
        self.thump = self.thump.max(speed);
        if self.knock.is_none_or(|k| k.speed < speed) {
            let back = self.rot.inverse();
            self.knock = Some(Knock {
                at: back * arm + Vec3::Y * CG_HEIGHT,
                push: back * out,
                speed,
            });
        }
    }

    /// How deep a point is in the body, seen from above, and the way out; `None` outside.
    fn inside(&self, point: Vec3) -> Option<(Vec3, f32)> {
        let p = self.rot.inverse() * (point - self.pos);
        let (dx, dz) = (HALF_WIDTH - p.x.abs(), HALF_LENGTH - p.z.abs());
        if dx <= 0.0 || dz <= 0.0 || !(-0.5..=0.9).contains(&p.y) {
            return None;
        }
        let out = if dx < dz {
            Vec3::X * p.x.signum()
        } else {
            Vec3::Z * p.z.signum()
        };
        Some((self.rot * out, dx.min(dz)))
    }
}
