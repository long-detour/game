//! One drive through a mile against the clock: when it begins and ends, whether it counts, and where
//! the car was all the way.

use bevy::prelude::*;
use road::{MILE, Road};

/// Seconds between two places that are kept.
const EACH: f64 = 0.1;
/// Metres from the middle of the road: farther out is a short cut.
const ASTRAY: f32 = 12.0;
/// Who stands no farther than this into a mile can still begin it.
const START: f32 = 10.0;
/// No car gets so far in one frame: it was put somewhere else.
const JUMP: f32 = 15.0;

/// Where the car was `t` seconds into the mile, seen from the mile's origin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    pub t: f32,
    pub s: f32,
    pub pos: Vec3,
    pub rot: Quat,
}

/// A whole mile, from its first metre to its last.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Run {
    pub seconds: f32,
    pub moments: Vec<Moment>,
}

impl Run {
    /// The car `t` seconds after the start; nothing once it has arrived.
    pub fn at(&self, t: f32) -> Option<(Vec3, Quat)> {
        let i = self.moments.partition_point(|m| m.t <= t);
        let (a, b) = (self.moments.get(i.max(1) - 1)?, self.moments.get(i.max(1))?);
        let k = ((t - a.t) / (b.t - a.t).max(1e-3)).clamp(0.0, 1.0);
        Some((a.pos.lerp(b.pos, k), a.rot.slerp(b.rot, k)))
    }

    /// When it first got `s` metres into the mile.
    pub fn when(&self, s: f32) -> f32 {
        let Some(i) = self.moments.iter().position(|m| m.s > s) else {
            return self.seconds;
        };
        let b = self.moments[i];
        let a = i.checked_sub(1).map_or(b, |i| self.moments[i]);
        let k = ((s - a.s) / (b.s - a.s).max(1e-3)).clamp(0.0, 1.0);
        a.t + (b.t - a.t) * k
    }

    /// As text, for the browser to keep. The first numbers say which road it was driven on.
    pub fn write(&self, road: [f32; 3]) -> String {
        let mut text = format!(
            "{:.1} {:.1} {:.1} {:.3}",
            road[0], road[1], road[2], self.seconds
        );
        for Moment { t, s, pos, rot } in &self.moments {
            text += &format!(" {t:.3} {s:.2} {:.2} {:.2} {:.2}", pos.x, pos.y, pos.z);
            text += &format!(" {:.4} {:.4} {:.4} {:.4}", rot.x, rot.y, rot.z, rot.w);
        }
        text
    }

    /// Nothing if it isn't one, or if the road has been changed since.
    pub fn read(text: &str, road: [f32; 3]) -> Option<Self> {
        let numbers: Result<Vec<f32>, _> = text.split(' ').map(str::parse).collect();
        let numbers = numbers
            .ok()
            .filter(|all| all.iter().all(|n| n.is_finite()))?;
        let (head, rest) = numbers.split_at_checked(4)?;
        if head.iter().zip(road).any(|(a, b)| (a - b).abs() > 0.11) || !rest.len().is_multiple_of(9)
        {
            return None;
        }
        let moments = rest.as_chunks::<9>().0.iter().map(|n| Moment {
            t: n[0],
            s: n[1],
            pos: Vec3::new(n[2], n[3], n[4]),
            rot: Quat::from_xyzw(n[5], n[6], n[7], n[8]).normalize(),
        });
        Some(Self {
            seconds: head[3],
            moments: moments.collect(),
        })
    }
}

/// What tells one road from another, for a mile.
pub fn shape(road: &Road, mile: i64) -> [f32; 3] {
    let placed = road.placed(mile);
    let middle = road.at((mile as f32 + 0.5) * MILE).pos - placed.origin;
    [placed.end().x, placed.end().y, middle.x]
}

/// Your car after the newest step.
#[derive(Clone, Copy)]
pub struct Now {
    /// Seconds driven since the game began.
    pub clock: f64,
    pub s: f32,
    pub lateral: f32,
    pub speed: f32,
    /// Another one after it was put back on the road.
    pub life: u32,
    /// Somebody drives, and not a robot or a replay. So watching a crash once more ends the mile, and
    /// that's meant: with a crash in it, it would hardly be anybody's best. So does getting out.
    pub yours: bool,
    pub pos: Vec3,
    pub rot: Quat,
}

/// The mile you're in, if you began it at its start.
#[derive(Clone)]
pub struct Going {
    pub mile: i64,
    began: f64,
    moments: Vec<Moment>,
}

impl Going {
    /// Seconds since its start.
    pub fn time(&self, clock: f64) -> f32 {
        (clock - self.began) as f32
    }
}

#[derive(Default)]
pub struct Race {
    pub going: Option<Going>,
    last: Option<(f32, u32)>,
}

impl Race {
    /// Once a frame. Returns the mile that has just been driven to its end, and how.
    pub fn watch(&mut self, now: &Now, road: &Road) -> Option<(i64, Run)> {
        let last = self.last.replace((now.s, now.life));
        if !now.yours || now.lateral.abs() > ASTRAY {
            self.going = None;
            return None;
        }
        let mile = road.index_at(now.s);
        let into = now.s - mile as f32 * MILE;
        // When it was exactly at the border, between two frames.
        let border = now.clock - f64::from(into / now.speed.max(1.0));
        let before = last.filter(|&(s, life)| life == now.life && (now.s - s).abs() < JUMP);
        let Some((before, _)) = before else {
            self.going = (into < START).then(|| Going::new(mile, now.clock));
            return None;
        };
        let was = road.index_at(before);
        if was == mile {
            if let Some(going) = &mut self.going {
                // From a standstill, the clock waits for you.
                if into < START && now.speed < 0.3 {
                    *going = Going::new(mile, now.clock);
                }
                going.keep(now, road);
            }
            return None;
        }
        let done = self.going.take();
        if was > mile {
            return None;
        }
        let mut next = Going::new(mile, border);
        next.keep(now, road);
        self.going = Some(next);
        let mut done = done?;
        let seconds = done.time(border);
        done.moments.push(done.moment(now, road));
        Some((
            done.mile,
            Run {
                seconds,
                moments: done.moments,
            },
        ))
    }
}

impl Going {
    fn new(mile: i64, began: f64) -> Self {
        Self {
            mile,
            began,
            moments: vec![],
        }
    }

    fn moment(&self, now: &Now, road: &Road) -> Moment {
        Moment {
            t: self.time(now.clock),
            s: now.s - self.mile as f32 * MILE,
            pos: now.pos - road.placed(self.mile).origin,
            rot: now.rot,
        }
    }

    fn keep(&mut self, now: &Now, road: &Road) {
        let due = self
            .moments
            .last()
            .is_none_or(|last| now.clock - self.began >= f64::from(last.t) + EACH - 0.001);
        if due {
            self.moments.push(self.moment(now, road));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPEED: f32 = 25.0;

    /// Drives evenly from `from` to `to`, 60 frames a second, and says what came of it.
    fn drive(
        race: &mut Race,
        road: &Road,
        (from, to): (f32, f32),
        change: impl Fn(&mut Now),
    ) -> Vec<(i64, Run)> {
        let frames = ((to - from) / SPEED * 60.0) as usize;
        let one = |i: usize| {
            let s = from + i as f32 / 60.0 * SPEED;
            let mut now = Now {
                clock: 100.0 + i as f64 / 60.0,
                s,
                lateral: 1.8,
                speed: SPEED,
                life: 0,
                yours: true,
                pos: road.at(s).pos,
                rot: Quat::IDENTITY,
            };
            change(&mut now);
            race.watch(&now, road)
        };
        (0..frames).filter_map(one).collect()
    }

    #[test]
    fn a_mile_takes_what_it_takes() {
        let road = Road::default();
        let runs = drive(
            &mut Race::default(),
            &road,
            (MILE - 50.0, MILE * 3.0 + 50.0),
            |_| {},
        );
        assert_eq!(runs.iter().map(|r| r.0).collect::<Vec<_>>(), [1, 2]);
        for (mile, run) in &runs {
            assert!((run.seconds - MILE / SPEED).abs() < 0.01, "{}", run.seconds);
            let half = run.seconds / 2.0;
            let (pos, _) = run.at(half).expect("on its way");
            let there = road.at((*mile as f32 + 0.5) * MILE).pos - road.placed(*mile).origin;
            assert!(pos.distance(there) < 0.3, "{pos} and {there}");
            assert!((run.when(MILE / 2.0) - half).abs() < 0.01);
            assert!(run.at(run.seconds + 1.0).is_none(), "it has arrived");
        }
    }

    #[test]
    fn only_a_whole_mile_counts() {
        let road = Road::default();
        let all = (6.0, MILE + 50.0);
        let count = |span, change: &dyn Fn(&mut Now)| {
            drive(&mut Race::default(), &road, span, change).len()
        };
        assert_eq!(count(all, &|_| {}), 1, "from the very start of the game");
        assert_eq!(
            count((40.0, MILE + 50.0), &|_| {}),
            0,
            "begun in the middle"
        );
        let halfway = |now: &Now| now.s > 800.0;
        assert_eq!(
            count(all, &|n| n.life = u32::from(halfway(n))),
            0,
            "put back on the road"
        );
        assert_eq!(count(all, &|n| n.yours = !halfway(n)), 0, "a robot");
        assert_eq!(
            count(all, &|n| n.lateral = if halfway(n) { 30.0 } else { 0.0 }),
            0,
            "a short cut"
        );
    }

    #[test]
    fn it_can_be_kept_as_text() {
        let road = Road::default();
        let (mile, run) = drive(&mut Race::default(), &road, (6.0, MILE + 50.0), |_| {}).remove(0);
        let shape = shape(&road, mile);
        let text = run.write(shape);
        assert!(text.len() < 100_000, "{} letters", text.len());
        let again = Run::read(&text, shape).expect("what was written");
        assert_eq!(again.moments.len(), run.moments.len());
        let (a, b) = (again.at(20.0), run.at(20.0));
        assert!(a.zip(b).is_some_and(|(a, b)| a.0.distance(b.0) < 0.02));
        assert!(
            Run::read(&text, [shape[0] + 5.0, shape[1], shape[2]]).is_none(),
            "another road"
        );
        assert!(Run::read("nonsense", shape).is_none() && Run::read("", shape).is_none());
        assert!(
            Run::read(&text[..text.len() - 9], shape).is_none(),
            "cut off"
        );
    }
}
