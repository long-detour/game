//! Where flocks sit, when they take fright, and how they fly. Nothing here draws.

use crate::storm::chance;
use bevy::math::Vec3;
use road::Road;

pub const BIRDS: usize = 14;

/// Metres of road for each flock.
const APART: f32 = 450.0;
/// Seconds before a car is there that they leave, and the nearest they let anything come, metres.
const FRIGHT: f32 = 1.75;
const CLOSE: f32 = 13.0;
/// The slowest of them hesitates this long, seconds.
const HESITATES: f32 = 0.3;
/// Metres a second, onward and up, and how high above where they sat they stop climbing.
const FAST: f32 = 10.5;
const CLIMB: f32 = 4.6;
const HIGH: f32 = 15.0;

#[derive(Clone, Copy, Default)]
pub struct Bird {
    pub at: Vec3,
    /// Which way it looks, sitting or flying.
    pub ahead: Vec3,
    /// Metres a second.
    going: Vec3,
    /// 0 its wings are folded, 1 spread.
    pub spread: f32,
    /// How far up its wings are, in radians.
    pub flap: f32,
    beat: f32,
    /// Seconds it hesitates.
    waits: f32,
    /// Where it wants to fly.
    away: Vec3,
    /// Numbers of its own, 0 to 1.
    own: [f32; 2],
}

pub struct Flock {
    pub birds: [Bird; BIRDS],
    /// Metres along the road.
    pub s: f32,
    pub middle: Vec3,
    /// White, by the water; else black.
    pub gulls: bool,
    /// Seconds since they took fright.
    pub fled: Option<f32>,
    clock: f32,
}

/// Where along the road the flock of stretch `k` sits.
pub fn place(k: i32) -> f32 {
    (k as f32 + 0.25 + 0.5 * chance(k as u32, 11)) * APART
}

/// The next flock from `s` on, far enough ahead to be a speck when it comes.
pub fn next(s: f32) -> i32 {
    let k = (s / APART).floor() as i32;
    (k..k + 3).find(|&k| place(k) > s + 60.0).unwrap_or(k + 2)
}

impl Flock {
    /// The flock of stretch `k`, or nobody, as birds don't sit out in the storm.
    pub fn settle(road: &Road, k: i32) -> Option<Self> {
        let s = place(k);
        if road.storm(s) > 0.0 || road.storm(s + 150.0) > 0.0 {
            return None;
        }
        let own = |bird: usize, n: u32| chance((k as u32).wrapping_mul(31) + bird as u32, n);
        let side = if chance(k as u32, 12) < 0.5 {
            -1.0
        } else {
            1.0
        };
        let here = road.at(s);
        // They leave to where the land falls away.
        let low = |side: f32| {
            let p = road.beside(s + 15.0, side * 30.0);
            road.height(p.x, p.z)
        };
        let off = if low(1.0) < low(-1.0) { 1.0 } else { -1.0 };
        let birds = std::array::from_fn(|i| {
            let along = s + (own(i, 1) + own(i, 2) - 1.0) * 6.0;
            let p = road.beside(along, side * 1.6 + (own(i, 3) + own(i, 4) - 1.0) * 3.2);
            let turn = own(i, 5) * std::f32::consts::TAU;
            let away = here.right * off * (0.5 + 0.6 * own(i, 6)) + here.fwd * (0.4 + own(i, 7));
            Bird {
                at: p.with_y(road.height(p.x, p.z)),
                ahead: Vec3::new(turn.sin(), 0.0, turn.cos()),
                away: away.with_y(0.0).normalize_or(here.fwd),
                waits: own(i, 8) * HESITATES,
                own: [own(i, 9), own(i, 10)],
                ..Default::default()
            }
        });
        Some(Self {
            birds,
            s,
            middle: here.pos,
            gulls: road.placed(road.index_at(s)).water().is_some(),
            fled: None,
            clock: 0.0,
        })
    }

    /// Whether something at `p` that goes at `going` frightens them.
    pub fn fears(&self, p: Vec3, going: Vec3) -> bool {
        let to = self.middle - p;
        let far = to.length();
        let closing = going.dot(to / far.max(0.1));
        far < CLOSE || (closing > 2.0 && (far - 5.0) / closing < FRIGHT)
    }

    pub fn flee(&mut self) {
        self.fled.get_or_insert(0.0);
    }

    pub fn live(&mut self, dt: f32) {
        self.clock += dt;
        let fled = self.fled.as_mut().map(|t| {
            *t += dt;
            *t
        });
        for bird in &mut self.birds {
            match fled {
                Some(t) if t > bird.waits => bird.fly(t - bird.waits, dt, self.middle.y),
                Some(_) => bird.ahead.y = 0.25,
                None => bird.peck(self.clock),
            }
        }
    }
}

impl Bird {
    /// Looks about, and now and then picks something up.
    fn peck(&mut self, clock: f32) {
        let [a, b] = self.own;
        let t = (clock * (0.22 + 0.16 * a) + b).fract();
        let down = |from: f32| 1.0 - ((t - from).abs() / 0.045).min(1.0);
        self.ahead.y = 0.18 - 0.95 * (down(0.3) + down(0.42)).min(1.0);
    }

    /// `t` seconds in the air. `ground` is the height they left.
    fn fly(&mut self, t: f32, dt: f32, ground: f32) {
        if self.spread == 0.0 {
            // The jump.
            self.going = self.away * 1.5 + Vec3::Y * 2.6;
        }
        self.spread = (t / 0.12).clamp(0.01, 1.0);
        // They part, then bend back towards one another.
        let bend = 0.35 * (t * (0.5 + 0.4 * self.own[0]) + self.own[1] * 6.0).sin();
        let away = self.away + self.away.cross(Vec3::Y) * bend;
        let left = ((ground + HIGH - self.at.y) / 5.0).clamp(0.05, 1.0);
        let wanted = away * FAST + Vec3::Y * CLIMB * left;
        self.going += (wanted - self.going) * (2.6 * dt).min(1.0);
        self.at += self.going * dt;
        let flat = self
            .going
            .with_y(self.going.y * 0.6)
            .normalize_or(self.away);
        self.ahead = self
            .ahead
            .lerp(flat, (9.0 * dt).min(1.0))
            .normalize_or(flat);
        // Hard at first, then at ease.
        let hard = (-t * 0.7).exp();
        self.beat += dt * (3.6 + 2.6 * hard + 0.8 * self.own[0]) * std::f32::consts::TAU;
        self.flap = 0.12 + (0.55 + 0.4 * hard) * self.beat.sin();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How near the car's body the birds come when it drives straight through where they sat.
    fn nearest(road: &Road, k: i32, speed: f32) -> f32 {
        let mut flock = Flock::settle(road, k).unwrap();
        let dt = 1.0 / 60.0;
        let mut s = flock.s - 150.0;
        let mut nearest = f32::MAX;
        while s < flock.s + 60.0 {
            s += speed * dt;
            let car = road.beside(s, 1.85);
            if flock.fears(car, road.at(s).fwd * speed) {
                flock.flee();
            }
            flock.live(dt);
            for bird in &flock.birds {
                // A box 4.6 m long, 1.9 wide and 1.4 high.
                let f = road.at(s);
                let to = bird.at - car;
                let out = Vec3::new(
                    to.dot(f.right).abs() - 0.95,
                    to.y - 1.4,
                    to.dot(f.fwd).abs() - 2.3,
                );
                nearest = nearest.min(out.max(Vec3::ZERO).length());
            }
        }
        nearest
    }

    #[test]
    fn nobody_is_hit() {
        let road = Road::default();
        let last = (road.len() as f32 * road::MILE / APART) as i32;
        for k in (0..last).filter(|&k| Flock::settle(&road, k).is_some()) {
            for speed in [3.0, 12.0, 25.0, 40.0, 60.0] {
                let near = nearest(&road, k, speed);
                assert!(near > 0.4, "flock {k} at {speed} m/s: {near} m");
            }
        }
    }

    #[test]
    fn they_stay_out_of_the_storm_and_the_next_is_ahead() {
        let road = Road::default();
        for k in 0..40 {
            assert!(Flock::settle(&road, k).is_none_or(|f| road.storm(f.s) == 0.0));
        }
        for s in (0..9000).map(|i| i as f32) {
            let far = place(next(s)) - s;
            assert!((60.0..APART * 2.0).contains(&far), "{far} m from {s}");
        }
    }
}
