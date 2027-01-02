//! A driver with no screen. It has a keyboard, like most people who'll play: each key is down or
//! up, and it looks at the road some way ahead.

pub mod crash;

use car::{COUPE, Car, Hit, Input, Make, STEP};
use glam::{Vec2, Vec3};
use road::{HALF_WIDTH, Road, Solid, Surface, Way};
use std::cell::RefCell;

/// The road as the car feels it. The game asks `ground` and `solid` too, so the robot drives the
/// same one.
#[derive(Default)]
pub struct Track(pub Road);

thread_local! {
    /// Kept from call to call, as this runs a thousand times a second.
    static NEAR: RefCell<Vec<Solid>> = const { RefCell::new(Vec::new()) };
}

impl car::Ground for Track {
    fn at(&self, x: f32, z: f32) -> Hit {
        ground(&self.0, x, z)
    }

    fn solid(&self, centre: Vec3, radius: f32) -> Option<(Vec3, f32)> {
        solid(&self.0, centre, radius)
    }

    fn water(&self, _x: f32, z: f32) -> Option<f32> {
        water(&self.0, z)
    }
}

/// How much of its grip the asphalt loses in a storm, and how much more in a puddle.
pub const WET: f32 = 0.26;
const PUDDLE: f32 = 0.18;

/// What a tyre finds at a place.
pub fn ground(road: &Road, x: f32, z: f32) -> Hit {
    let g = road.ground(x, z);
    let mut hit = match g.surface {
        Surface::Asphalt => Hit::asphalt(g.height, g.normal),
        Surface::Gravel => Hit::gravel(g.height, g.normal),
        Surface::Grass => Hit::grass(g.height, g.normal),
    };
    let wet = road.storm(g.s);
    if wet > 0.0 {
        // Loose ground loses less than asphalt does.
        let lost = if g.surface == Surface::Asphalt {
            WET
        } else {
            WET * 0.5
        };
        let puddle = road.puddle(g.s, g.lateral).min(0.5) * 2.0 * wet;
        hit.grip *= 1.0 - lost * wet - PUDDLE * puddle;
        hit.drag += 0.10 * puddle;
    }
    hit
}

/// How high the lake stands there, if this mile has one. Far above it nobody needs to ask.
pub fn water(road: &Road, z: f32) -> Option<f32> {
    road.placed(road.index_of(z)).water()
}

/// The deepest that a ball is in something solid: the way out, and how far.
pub fn solid(road: &Road, centre: Vec3, radius: f32) -> Option<(Vec3, f32)> {
    NEAR.with_borrow_mut(|near| {
        road.solids_near(centre.x, centre.z, radius, near);
        // Trees and rails are upright, so only the way along the ground counts.
        let here = Vec2::new(centre.x, centre.z);
        near.iter()
            .map(|solid| {
                let out = (here - solid.nearest(here)).normalize_or(Vec2::Y);
                (Vec3::new(out.x, 0.0, out.y), radius - solid.distance(here))
            })
            .max_by(|a, b| a.1.total_cmp(&b.1))
    })
}

/// How the robot drives.
#[derive(Clone, Copy, Debug)]
pub struct Style {
    /// What it drives.
    pub make: &'static Make,
    /// The road it follows.
    pub way: Way,
    /// Metres right of the middle that it aims for.
    pub lane: f32,
    /// Never faster than this, m/s.
    pub top: f32,
    /// How hard it takes bends, m/s² sideways.
    pub bends: f32,
}

/// For `..Style::default()`: a coupe, out for a look at the view.
impl Default for Style {
    fn default() -> Self {
        Self {
            make: &COUPE,
            way: Way::Long,
            lane: HALF_WIDTH / 2.0,
            top: 17.0,
            bends: 3.5,
        }
    }
}

/// What the keyboard does this step.
pub fn keys(car: &Car, road: &Road, style: &Style) -> Input {
    let (s, _) = road.nearest_on(style.way, car.pos.x, car.pos.z);
    let v = car.speed();

    // The slowest bend in sight, with room to brake for it at an easy 5 m/s².
    let mut target = style.top;
    let sight = 10.0 + v * v / 10.0;
    let mut d = 0.0;
    while d < sight {
        let bend = (style.bends
            / road
                .on_near(style.way, s + d, car.pos.z)
                .curvature
                .abs()
                .max(1e-5))
        .sqrt();
        target = target.min((bend * bend + 10.0 * d).sqrt());
        d += 4.0;
    }

    let ahead = road.on_near(style.way, s + 3.0 + v * 0.4, car.pos.z);
    let to = ahead.pos + ahead.right * style.lane - car.pos;
    let forward = car.forward();
    let off = Vec2::new(forward.x, forward.z).angle_to(Vec2::new(to.x, to.z));
    // Where the nose will point in a moment, so that the key comes up in time.
    let off = off - car.yaw_rate() * 0.12;
    Input {
        steer: if off.abs() > 0.022 { off.signum() } else { 0.0 },
        throttle: if v < target { 1.0 } else { 0.0 },
        brake: if v > target + 1.2 { 1.0 } else { 0.0 },
        handbrake: false,
        boost: false,
        analog: false,
        bend: bend(car, road),
    }
}

/// The bend just ahead, for the help the car gives a keyboard; 0 off the road or facing
/// another way.
pub fn bend(car: &Car, road: &Road) -> f32 {
    let way = road.way_at(car.pos.x, car.pos.z);
    let (s, lateral) = road.nearest_on(way, car.pos.x, car.pos.z);
    let here = road.on_near(way, s + car.speed() * 0.1, car.pos.z);
    let along = car.forward().dot(here.fwd) > 0.8;
    if along && lateral.abs() < here.half_width {
        here.curvature
    } else {
        0.0
    }
}

/// How a drive went.
#[derive(Clone, Copy, Debug, Default)]
pub struct Report {
    /// Metres of road covered, and in how many seconds.
    pub distance: f32,
    pub seconds: f32,
    pub fastest: f32,
    /// Not counting the first seconds, when it sets off.
    pub slowest: f32,
    pub slowest_at: f32,
    /// The farthest the car's middle got from the lane it aims for.
    pub astray: f32,
    pub astray_at: f32,
    /// The least room between the car's middle and the asphalt's edge.
    pub room: f32,
    pub room_at: f32,
    /// The hardest hit, and where it was.
    pub thump: f32,
    pub thump_at: f32,
    /// The longest time with no wheel on the ground.
    pub flying: f32,
    pub flying_at: f32,
    /// The hardest push up or down, in g, apart from the 1 g of standing still.
    pub heave: f32,
    pub steering_changes: u32,
}

/// Keeps the worst, and where it was.
fn keep(worst: (&mut f32, &mut f32), now: f32, s: f32, worse: impl Fn(f32, f32) -> bool) {
    if worse(now, *worst.0) {
        (*worst.0, *worst.1) = (now, s);
    }
}

/// Drives from `from` to `to`, metres along the road, or says where it gave up.
pub fn drive(track: &Track, from: f32, to: f32, style: &Style) -> Result<Report, String> {
    let f = track.0.on(style.way, from);
    let mut car = Car::of(style.make, f.pos + f.right * style.lane, f.fwd, f.up);
    let mut report = Report {
        slowest: f32::MAX,
        room: f32::MAX,
        ..Report::default()
    };
    let (mut best, mut since, mut air, mut steer) = (from, 0.0, 0.0, 0.0);
    loop {
        let input = keys(&car, &track.0, style);
        if input.steer != steer {
            steer = input.steer;
            report.steering_changes += 1;
        }
        let before = car.vel;
        car.step(&input, track);
        report.seconds += STEP;

        if !car.pos.is_finite() {
            return Err(format!("the physics blew up: {}", track.0.name_of(best)));
        }
        let (s, lateral) = track.0.nearest_on(style.way, car.pos.x, car.pos.z);
        if s > best + 0.5 {
            (best, since) = (s, 0.0);
        } else {
            since += STEP;
        }
        if since > 6.0 {
            return Err(format!(
                "stuck: {}, {lateral:.1} m from the middle, {:.0} km/h, {:.0} m short of where it was",
                track.0.name_of(s),
                car.speed() * 3.6,
                best - s
            ));
        }
        report.distance = best - from;
        report.fastest = report.fastest.max(car.speed());
        let r = &mut report;
        let astray = (lateral - style.lane).abs();
        keep((&mut r.astray, &mut r.astray_at), astray, s, |a, b| a > b);
        let room = HALF_WIDTH - lateral.abs();
        keep((&mut r.room, &mut r.room_at), room, s, |a, b| a < b);
        let thump = (&mut r.thump, &mut r.thump_at);
        keep(thump, car.thump, s, |a, b| a > b);
        air = if car.wheels.iter().all(|w| w.load <= 0.0) {
            air + STEP
        } else {
            0.0
        };
        keep((&mut r.flying, &mut r.flying_at), air, s, |a, b| a > b);
        if r.seconds > 8.0 {
            let slowest = (&mut r.slowest, &mut r.slowest_at);
            keep(slowest, car.speed(), s, |a, b| a < b);
            let push = (car.vel.y - before.y) / STEP / 9.81;
            r.heave = r.heave.max(push.abs());
        }
        if s >= to {
            return Ok(report);
        }
    }
}
