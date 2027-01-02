//! The race track's place beside the long road: where the lap lies in the world, and how its land
//! passes into the land of the miles round it.

use crate::{
    Frame, Ground, MILE, Placed, Road, Solid, Way,
    lap::Lap,
    noise::lerp,
    noise::smoothstep,
    side::{self, SideRoad},
};
use glam::{Vec2, Vec3};
use std::sync::Arc;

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
/// Nothing of the mile's stands this near to the side road's asphalt.
const CLEAR: f32 = 4.0;
/// From the lap's middle to the gate behind the main stand.
const GATE: f32 = 78.0;

pub(crate) struct Joined {
    pub lap: Arc<Lap>,
    /// From the long road to the lap. It's made last, as it's laid on the land of both.
    pub side: Option<SideRoad>,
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
        let lap = Arc::new(Lap::new());
        let (mut low, mut high) = (Vec2::MAX, Vec2::MIN);
        for s in 0..lap.length() as i32 {
            let p = lap.at(s as f32).pos;
            low = low.min(Vec2::new(p.x, p.z));
            high = high.max(Vec2::new(p.x, p.z));
        }
        Self {
            lap,
            side: None,
            middle: (low + high) * 0.5,
            reach: (high - low) * 0.5 + OWN + SEAM,
            way: Vec2::from_angle(TURNED.to_radians()),
        }
    }

    /// From the world to the lap. `round` is where the miles began again.
    pub fn own(&self, place: Vec3, round: Vec3) -> Vec2 {
        let p = Vec2::new(place.x - round.x, place.z - round.z) - MIDDLE;
        self.middle + Vec2::new(self.way.x, -self.way.y).rotate(p)
    }

    /// The gate behind the main stand, and the way one drives in: where the yard begins.
    pub fn gate(&self) -> (Vec3, Vec2) {
        let start = self.at(0.0);
        let p = start.pos - start.right * GATE;
        (p, Vec2::new(start.right.x, start.right.z).normalize())
    }

    /// The lap's frame in the world.
    pub fn at(&self, s: f32) -> Frame {
        let frame = self.lap.at(s);
        Frame {
            pos: self.place(frame.pos, Vec3::ZERO),
            fwd: self.turned(frame.fwd),
            right: self.turned(frame.right),
            up: self.turned(frame.up),
            ..frame
        }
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

impl Road {
    /// The long road with the race track beside it, and a road from one to the other, all in one
    /// land. The game doesn't use it yet.
    pub fn world() -> Self {
        let joined = Joined::new();
        let gate = joined.gate();
        let mut world = Self {
            joined: Some(joined),
            ..Self::default()
        };
        let start = world.at(side::LEAVES).pos;
        let side = SideRoad::new(Vec2::new(start.x, start.z), gate, |p| {
            world.height(p.x, p.y)
        });
        if let Some(joined) = &mut world.joined {
            joined.side = Some(side);
        }
        for i in 0..world.miles.len() {
            let higher = world.stands_higher(i as i64);
            world.miles[i].stand_again(&higher);
            let more = side::woods::planted(&world, i as i64);
            world.miles[i].stand_too(more);
        }
        for sign in side::signs::signs(&world) {
            let index = world.index_of(sign.foot.z);
            let from = world.placed(index).origin;
            let solid = sign.solid();
            world.miles[index as usize].add_solid(Solid {
                a: solid.a - from,
                b: solid.b - from,
                ..solid
            });
        }
        world
    }

    /// How much higher each thing of a mile stands for the land having changed: see `stand_again`.
    fn stands_higher(&self, index: i64) -> Vec<Option<f32>> {
        let placed = self.placed(index);
        let each = placed.props().iter().map(|prop| {
            let (x, z) = (prop.pos.x + placed.origin.x, prop.pos.z + placed.origin.z);
            let on_side = self.nearest_on(Way::Side, x, z).1.abs() < side::HALF + CLEAR;
            let on_lap = self.nearest_on(Way::Lap, x, z).1.abs() < OWN;
            let before = placed.built.height(prop.pos.x, prop.pos.z) + placed.origin.y;
            (!on_side && !on_lap).then(|| self.height(x, z) - before)
        });
        each.collect()
    }

    /// Where a place on one of the roads is. The side road's and the lap's are those of the first
    /// round of the miles. A road this world doesn't have is the only one there is.
    pub fn on(&self, way: Way, s: f32) -> Frame {
        match (way, &self.joined) {
            (Way::Lap, Some(joined)) => joined.at(s),
            (Way::Side, Some(joined)) => {
                joined.side.as_ref().map_or_else(|| self.at(s), |r| r.at(s))
            }
            _ => self.at(s),
        }
    }

    /// The same in the round of the miles that `z` is in.
    pub fn on_near(&self, way: Way, s: f32, z: f32) -> Frame {
        let mut frame = self.on(way, s);
        if way != Way::Long && self.joined.is_some() {
            frame.pos += self.round(&self.placed(self.index_of(z)));
        }
        frame
    }

    /// How far along one of the roads a place is, and how far to the right of its middle.
    pub fn nearest_on(&self, way: Way, x: f32, z: f32) -> (f32, f32) {
        match (way, &self.joined) {
            (Way::Lap, Some(joined)) => {
                let round = self.round(&self.placed(self.index_of(z)));
                let own = joined.own(Vec3::new(x, 0.0, z), round);
                joined.lap.nearest(own.x, own.y)
            }
            (Way::Side, Some(joined)) => match &joined.side {
                Some(side) => {
                    let round = self.round(&self.placed(self.index_of(z)));
                    side.nearest(Vec2::new(x - round.x, z - round.z))
                }
                None => self.nearest(x, z),
            },
            _ => self.nearest(x, z),
        }
    }

    /// How long the side road is, if this world has one.
    pub fn side_length(&self) -> Option<f32> {
        let side = self.joined.as_ref()?.side.as_ref()?;
        Some(side.length())
    }

    /// Where on the long road that one turns off, in the round of the miles that `z` is in.
    pub fn leaves_at(&self, z: f32) -> Option<f32> {
        let many = self.miles.len() as i64;
        let round = self.index_of(z).div_euclid(many);
        self.side_length()
            .map(|_| side::LEAVES + (round * many) as f32 * MILE)
    }

    /// Where the miles began again, with the track beside them, for somebody that far along them. Where the
    /// track is all there is, it's never anywhere else.
    pub fn began(&self, s: f32) -> Vec3 {
        if self.joined.is_none() {
            return Vec3::ZERO;
        }
        let round = self.index_at(s).div_euclid(self.miles.len() as i64);
        self.starts[self.miles.len()] * round as f32
    }

    /// Once round the race track, whether it's all there is or beside the miles.
    pub fn lap_length(&self) -> Option<f32> {
        let beside = self.joined.as_ref().map(|joined| joined.lap.length());
        self.lap().map(|lap| lap.length()).or(beside)
    }

    /// Where the miles began again, for one of them.
    pub(crate) fn round(&self, placed: &Placed) -> Vec3 {
        let n = self.miles.len() as i64;
        self.starts[self.miles.len()] * placed.index.div_euclid(n) as f32
    }

    /// The race track by itself, in its own places, if there's one beside the miles. It isn't worked out again.
    pub fn track_beside(&self) -> Option<Self> {
        Some(Self::only(self.joined.as_ref()?.lap.clone()))
    }

    /// Where the lap lies, if it's beside the miles: what has to be added to its own places once
    /// they're turned by so many radians round Y.
    pub fn lap_lies(&self) -> Option<(Vec3, f32)> {
        let joined = self.joined.as_ref()?;
        let turned = -TURNED.to_radians();
        Some((joined.place(Vec3::ZERO, Vec3::ZERO), turned))
    }

    /// How far outside of the lap's fine strip of ground a place is, less than 0 within it: see
    /// `Lap::reach`. Nothing far from the lap, or where there's none beside the miles.
    pub fn off_strip(&self, x: f32, z: f32) -> Option<f32> {
        let joined = self.joined.as_ref()?;
        let round = self.round(&self.placed(self.index_of(z)));
        let own = joined.own(Vec3::new(x, 0.0, z), round);
        if (own - joined.middle).abs().cmpgt(joined.reach).any() {
            return None;
        }
        let (s, lateral) = joined.lap.nearest(own.x, own.y);
        Some(lateral.abs() - joined.lap.reach_near(s, lateral.signum()))
    }

    /// What's solid beside the lap where it lies in the world, added to the rest.
    pub(crate) fn lap_solids(&self, x: f32, z: f32, reach: f32, out: &mut Vec<Solid>) {
        let Some(joined) = &self.joined else { return };
        let round = self.round(&self.placed(self.index_of(z)));
        let own = joined.own(Vec3::new(x, 0.0, z), round);
        if (own - joined.middle).abs().cmpgt(joined.reach).any() {
            return;
        }
        let from = out.len();
        joined.lap.solids_near(own.x, own.y, reach, out);
        for solid in &mut out[from..] {
            solid.a = joined.place(solid.a, round);
            solid.b = joined.place(solid.b, round);
        }
    }

    /// The road a place belongs to.
    pub fn way_at(&self, x: f32, z: f32) -> Way {
        match self.joined {
            Some(_) => self.ground(x, z).way,
            None => Way::Long,
        }
    }
}
