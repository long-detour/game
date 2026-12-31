//! Hitting things: rails, trees, the ground and other cars. A car with a cage gives way (`crumple`,
//! `crash`); one without bounces off (`collide`, `bump`).

use crate::{
    BODY_BALLS, BODY_RADIUS, CG_HEIGHT, Car, EDGE, Ground, HALF_LENGTH, HALF_WIDTH, Knock, MASS,
    PITCH_INERTIA, ROLL_INERTIA, STEP, SUBSTEPS, YAW_INERTIA,
};
use glam::Vec3;
use wreck::{Push, REACH, Wreck};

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

/// How far the body goes from its middle, to the front or the back.
fn half_length(z: f32) -> f32 {
    REACH
        + if z < 0.0 {
            -Wreck::LOW.z
        } else {
            Wreck::HIGH.z
        }
}

/// Points round a car's edge as it is now, in the world.
fn edge<'a>(car: &'a Car, wreck: &'a Wreck) -> impl Iterator<Item = Vec3> + 'a {
    let (origin, turn) = car.model();
    EDGE.iter().map(move |&(x, z)| {
        let p = Vec3::new(x * HALF_WIDTH, BUMPERS, z * half_length(z));
        origin + turn * (p + wreck.moved_at(p))
    })
}

/// How far out a car's side or end is as it is now, in the model's frame: `out` says which.
fn face(wreck: &Wreck, out: Vec3, aside: f32) -> f32 {
    let half = if out.z == 0.0 {
        HALF_WIDTH
    } else {
        half_length(out.z)
    };
    let across = Vec3::new(out.z.abs(), 0.0, out.x.abs());
    let on = out * half + across * aside + Vec3::Y * BUMPERS;
    half + wreck.moved_at(on).dot(out)
}

/// The side or end of a car, in its own frame, that looks the most this way in the world.
fn facing(car: &Car, way: Vec3) -> Vec3 {
    let way = car.model().1.inverse() * way;
    if way.x.abs() > way.z.abs() {
        Vec3::X * way.x.signum()
    } else {
        Vec3::Z * way.z.signum()
    }
}

/// How deep a point in the world is in a car as it is now, and the way out through one `side`.
fn within(car: &Car, wreck: &Wreck, point: Vec3, side: Vec3) -> Option<(Vec3, f32)> {
    let (origin, turn) = car.model();
    let p = turn.inverse() * (point - origin);
    if p.x.abs() > HALF_WIDTH || p.z.abs() > half_length(p.z) || !(0.0..=1.4).contains(&p.y) {
        return None;
    }
    let aside = if side.x == 0.0 { p.x } else { p.z };
    let depth = face(wreck, side, aside) - p.dot(side);
    (depth > 0.0).then(|| (turn * side, depth))
}

/// Which way `a` gets out of `b`: where they overlap the least. One way for the whole of both:
/// if each corner took its own nearest way out, two cars in line would slip past each other.
fn apart(a: (&Car, &Wreck), b: (&Car, &Wreck)) -> Vec3 {
    let between = a.0.model().0 - b.0.model().0;
    let reach = |(car, wreck): (&Car, &Wreck), way: Vec3| {
        let side = facing(car, way);
        let half = [-0.6, 0.0, 0.6].map(|aside| face(wreck, side, aside));
        let other = if side.x == 0.0 {
            HALF_WIDTH
        } else {
            Wreck::HIGH.z
        };
        let straight = (car.model().1 * side).dot(way).min(1.0);
        half[0].min(half[1]).min(half[2]) * straight + other * (1.0 - straight * straight).sqrt()
    };
    let ways = [a.0, b.0].into_iter().flat_map(|car| {
        let turn = car.model().1;
        [turn * Vec3::X, turn * Vec3::Z]
    });
    let overlap = |way: Vec3| reach(a, -way) + reach(b, way) - between.dot(way);
    ways.map(|way| way * between.dot(way).signum())
        .min_by(|x, y| overlap(*x).total_cmp(&overlap(*y)))
        .unwrap_or(Vec3::X)
}

/// The height at which cars meet, in the model's frame.
const BUMPERS: f32 = 0.56;

/// Two cars that touch fold into each other, with the same force on both.
pub fn crash(a: (&mut Car, &mut Wreck), b: (&mut Car, &mut Wreck)) {
    let ((a, wreck_a), (b, wreck_b)) = (a, b);
    if a.pos.distance_squared(b.pos) > 5.0 * 5.0 {
        return;
    }
    let way = apart((a, wreck_a), (b, wreck_b));
    let (side_a, side_b) = (facing(a, -way), facing(b, way));
    let of_a = edge(a, wreck_a).filter_map(|p| Some((p, within(b, wreck_b, p, side_b)?, 1.0)));
    let of_b = edge(b, wreck_b).filter_map(|p| Some((p, within(a, wreck_a, p, side_a)?, -1.0)));
    let deepest = of_a.chain(of_b).max_by(|x, y| x.1.1.total_cmp(&y.1.1));
    let Some((point, (way, depth), sign)) = deepest else {
        return;
    };
    // `out` pushes `a` away. Each gives half of the way, a bit at a time.
    let (middle, out) = (point + way * depth * 0.5, way * sign);
    let mut force = 0.0;
    for part in 1..=SUBSTEPS {
        let still = depth * 0.5 * (1.0 - part as f32 / SUBSTEPS as f32);
        let dt = STEP / SUBSTEPS as f32;
        let push_a = a.press(wreck_a, dt, |p| against(p, middle - out * still, out));
        let push_b = b.press(wreck_b, dt, |p| against(p, middle + out * still, -out));
        force += (push_a.force.length() + push_b.force.length()) * 0.5 / SUBSTEPS as f32;
    }
    let (arm_a, arm_b) = (middle - a.pos, middle - b.pos);
    let v = a.vel + a.ang.cross(arm_a) - b.vel - b.ang.cross(arm_b);
    let into = -v.dot(out);
    let hit = blow(
        force * STEP,
        into,
        a.yields(arm_a, out) + b.yields(arm_b, out),
    );
    let along = v + out * into;
    let slide = along.length();
    let mut push = out * hit;
    if slide > 0.01 {
        let axis = -along / slide;
        push += axis * (hit * 0.3).min(slide / (a.yields(arm_a, axis) + b.yields(arm_b, axis)));
    }
    a.kick(arm_a, push);
    b.kick(arm_b, -push);
    if into > 0.0 {
        a.struck(arm_a, out, into * 0.6);
        b.struck(arm_b, -out, into * 0.6);
    }
}

/// How deep a ball at `p` is behind the wall through `middle` that faces `out`, near its middle.
fn against(p: Vec3, middle: Vec3, out: Vec3) -> Option<(Vec3, f32)> {
    let from = p - middle;
    let depth = REACH - from.dot(out);
    let aside = (from - out * from.dot(out)).length();
    (depth > 0.0 && aside < 1.0).then_some((out, depth))
}

/// The part of its force that bent metal gives back.
const SPRINGS_BACK: f32 = 0.1;
/// How much of a push reaches the car: what stops it at most, and little once it's going back.
fn blow(push: f32, into: f32, yields: f32) -> f32 {
    if into > 0.0 {
        push.min(into * 1.1 / yields)
    } else {
        push * SPRINGS_BACK
    }
}

/// The cabin gives no more: balls in the model's frame, as [`BODY_BALLS`].
const CABIN: [(f32, f32, f32); 6] = [
    (-0.40, 0.58, -0.45),
    (0.40, 0.58, -0.45),
    (-0.40, 0.58, 0.05),
    (0.40, 0.58, 0.05),
    (-0.40, 0.58, 0.60),
    (0.40, 0.58, 0.60),
];

impl Car {
    /// Presses the cage against something in the world, and says with what force, in the world.
    fn press(
        &mut self,
        wreck: &mut Wreck,
        dt: f32,
        touch: impl Fn(Vec3) -> Option<(Vec3, f32)>,
    ) -> Push {
        let (origin, turn) = self.model();
        let back = turn.inverse();
        let before = wreck.version();
        let push = wreck.press(dt, |p| {
            touch(origin + turn * p).map(|(out, depth)| (back * out, depth))
        });
        if wreck.version() != before {
            self.feel(wreck);
        }
        Push {
            force: turn * push.force,
            at: origin + turn * push.at,
        }
    }

    /// Trees and rails: the metal takes the blow, and slows the car as it folds.
    pub(crate) fn crumple(&mut self, ground: &impl Ground, wreck: &mut Wreck, dt: f32) {
        // Nothing near is the rule, and then this is all it costs.
        if !wreck.awake() && ground.solid(self.pos, HALF_LENGTH + 0.4).is_none() {
            return;
        }
        let push = self.press(wreck, dt, |p| {
            ground.solid(p, REACH).filter(|hit| hit.1 > 0.0)
        });
        let force = push.force.length();
        if force > 0.0 {
            let (arm, out) = (push.at - self.pos, push.force / force);
            let v = self.vel + self.ang.cross(arm);
            let into = -v.dot(out);
            let hit = blow(force * dt, into, self.yields(arm, out));
            self.kick(arm, out * hit);
            self.rub(arm, v + out * into, hit * 0.25);
            if into > 0.0 {
                self.struck(arm, out, into);
            }
        }
        for (x, y, z) in CABIN {
            let arm = self.rot * Vec3::new(x, y - CG_HEIGHT, z);
            if let Some((out, depth)) = ground.solid(self.pos + arm, BODY_RADIUS) {
                self.push(arm - out * BODY_RADIUS, out, depth, 0.25);
            }
        }
    }

    pub(crate) fn collide(&mut self, ground: &impl Ground, bends: bool) {
        // Five balls along each side and end stand for the body.
        for (x, y, z) in BODY_BALLS {
            let arm = self.rot * Vec3::new(x, y - CG_HEIGHT, z);
            let centre = self.pos + arm;
            let under = ground.at(centre.x, centre.z);
            let depth = (under.height - centre.y) * under.normal.y + BODY_RADIUS;
            if depth > 0.0 {
                self.push(arm - under.normal * BODY_RADIUS, under.normal, depth, 0.5);
            }
            if !bends && let Some((out, depth)) = ground.solid(centre, BODY_RADIUS) {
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
        self.rub(arm, v + out * into, hit * friction);
        self.struck(arm, out, into);
    }

    /// Holds back what slides `along`, with this much at most.
    fn rub(&mut self, arm: Vec3, along: Vec3, most: f32) {
        let slide = along.length();
        if slide > 0.01 {
            let axis = -along / slide;
            let rub = most.min(slide / self.yields(arm, axis));
            self.kick(arm, axis * rub);
        }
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
