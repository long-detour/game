//! The race track's place beside the long road: where the lap lies in the world, and how its land
//! passes into the land of the miles round it.

use crate::{Ground, Way, lap::Lap, noise::lerp, noise::smoothstep};
use glam::{Vec2, Vec3};

/// In the second mile, on the left. `examples/room.rs` on the branch `raven/mile` looked for it: the
/// flattest place with no lake, and with a wood between it and the road.
const MIDDLE: Vec2 = Vec2::new(-1080.0, -2080.0);
const TURNED: f32 = 195.0;
/// How high the start line lies, metres in the world.
const UP: f32 = 60.0;
/// The lap's own land goes this far from its middle, and over so many metres more it passes into the
/// other. Further out nobody asks the lap.
const OWN: f32 = 120.0;
const SEAM: f32 = 160.0;

pub(crate) struct Joined {
    pub lap: Lap,
    /// The middle of the lap in its own coordinates, and half of what it covers, land and all.
    middle: Vec2,
    reach: Vec2,
    way: Vec2,
}

/// A place the lap has a say in: where that is for the lap, and how much of a say, 0 to 1.
struct Here {
    own: Vec2,
    share: f32,
}

impl Joined {
    pub fn new() -> Self {
        let lap = Lap::new();
        let (mut low, mut high) = (Vec2::MAX, Vec2::MIN);
        for s in 0..lap.length() as i32 {
            let p = lap.at(s as f32).pos;
            low = low.min(Vec2::new(p.x, p.z));
            high = high.max(Vec2::new(p.x, p.z));
        }
        Self {
            lap,
            middle: (low + high) * 0.5,
            reach: (high - low) * 0.5 + OWN + SEAM,
            way: Vec2::from_angle(TURNED.to_radians()),
        }
    }

    /// From the world to the lap. `round` is where the miles began again.
    fn own(&self, place: Vec3, round: Vec3) -> Vec2 {
        let p = Vec2::new(place.x - round.x, place.z - round.z) - MIDDLE;
        self.middle + Vec2::new(self.way.x, -self.way.y).rotate(p)
    }

    /// A direction of the lap's, in the world.
    pub fn turned(&self, v: Vec3) -> Vec3 {
        let flat = self.way.rotate(Vec2::new(v.x, v.z));
        Vec3::new(flat.x, v.y, flat.y)
    }

    /// A place of the lap's, in the world.
    pub fn place(&self, p: Vec3, round: Vec3) -> Vec3 {
        let flat = MIDDLE + self.way.rotate(Vec2::new(p.x, p.z) - self.middle);
        round + Vec3::new(flat.x, p.y + UP, flat.y)
    }

    fn here(&self, x: f32, z: f32, round: Vec3) -> Option<Here> {
        let own = self.own(Vec3::new(x, 0.0, z), round);
        if (own - self.middle).abs().cmpgt(self.reach).any() {
            return None;
        }
        let (s, _) = self.lap.nearest(own.x, own.y);
        let line = self.lap.at(s);
        // From the middle, not from the edge: where two parts of the lap are as near, one may be
        // wider, and there would be a step between them.
        let out = own.distance(Vec2::new(line.pos.x, line.pos.z));
        let share = 1.0 - smoothstep(OWN, OWN + SEAM, out);
        (share > 0.0).then_some(Here { own, share })
    }

    /// How high it is there, if the lap has a say. `other` is the land without it.
    pub fn height(&self, x: f32, z: f32, round: Vec3, other: impl FnOnce() -> f32) -> Option<f32> {
        let here = self.here(x, z, round)?;
        let own = self.lap.height(here.own.x, here.own.y) + UP + round.y;
        Some(match here.share {
            1.0 => own,
            share => lerp(other(), own, share),
        })
    }

    pub fn ground(
        &self,
        x: f32,
        z: f32,
        round: Vec3,
        other: impl FnOnce() -> Ground,
    ) -> Option<Ground> {
        let here = self.here(x, z, round)?;
        let own = self.lap.ground(here.own.x, here.own.y);
        let own = Ground {
            height: own.height + UP + round.y,
            normal: self.turned(own.normal),
            way: Way::Lap,
            ..own
        };
        if here.share == 1.0 {
            return Some(own);
        }
        let other = other();
        // Whose land it is more, says what grows there.
        let most = if here.share > 0.5 { own } else { other };
        Some(Ground {
            height: lerp(other.height, own.height, here.share),
            normal: other.normal.lerp(own.normal, here.share).normalize(),
            ..most
        })
    }
}
