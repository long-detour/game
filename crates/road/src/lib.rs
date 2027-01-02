//! The road, mile by mile: where it goes, the land around it, and what stands beside it.
//!
//! No engine and no screen here, so a robot can drive it. The car, the pictures and the checks
//! all ask this crate, so they can't disagree about where the ground is.
//!
//! Metres. Y is up. The road sets out towards -Z, so `lateral` (sideways) is positive to the right.

pub mod built;
pub mod cafe;
mod joined;
pub mod lap;
mod mile;
pub mod miles;
pub mod noise;
pub mod side;

pub use mile::{Along, Kind, Land, Mile, Prop, Puddle, Row, Side, Solid, Step};

use built::Built;
use glam::{Vec2, Vec3};
use joined::Joined;
use lap::Lap;
use std::sync::{Arc, OnceLock};

/// A mile, in metres.
pub const MILE: f32 = 1609.344;
/// From the middle of the road to the edge of the asphalt.
pub const HALF_WIDTH: f32 = 3.7;
/// How far the gravel goes on past the asphalt.
pub const SHOULDER: f32 = 1.3;

/// A point on the middle of the road, and which way it goes.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub pos: Vec3,
    pub fwd: Vec3,
    pub right: Vec3,
    pub up: Vec3,
    /// 1 / the bend's radius; positive bends right.
    pub curvature: f32,
    /// How much the height grows for each metre along.
    pub grade: f32,
    /// How much the height drops for each metre to the right.
    pub bank: f32,
    pub half_width: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    Asphalt,
    Gravel,
    Grass,
}

/// The roads of this world. How far along one is only says something together with which it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Long,
    /// From the long road to the lap.
    Side,
    Lap,
}

#[derive(Clone, Copy, Debug)]
pub struct Ground {
    pub height: f32,
    pub normal: Vec3,
    pub surface: Surface,
    /// The road it belongs to.
    pub way: Way,
    /// Distance along that road, and to the right of its middle.
    pub s: f32,
    pub lateral: f32,
}

/// Every mile joined up. The list repeats for ever, in both directions.
pub struct Road {
    miles: Vec<Built>,
    /// Where each mile starts within one lap; one longer than `miles`.
    starts: Vec<Vec3>,
    finds: Vec<Finds>,
    /// The race track, if it's that instead. Then the only mile is a bare one that nobody sees.
    lap: Option<Arc<Lap>>,
    /// The race track where it lies beside the miles.
    joined: Option<Joined>,
}

/// What the game has looked for in a mile. Each takes some milliseconds, too long while one drives,
/// so it's kept. Counted from where the mile starts, as that's the same in every lap.
#[derive(Default)]
pub struct Finds {
    /// Where the rowing boat lies, and which way it points, radians.
    pub boat: OnceLock<Option<(Vec3, f32)>>,
    /// The campfire, and which way the water is.
    pub fire: OnceLock<Option<(Vec3, Vec3)>>,
}

/// One mile where it lies in the world: the `index`th, counting from 0 at the start.
#[derive(Clone, Copy)]
pub struct Placed<'a> {
    pub index: i64,
    pub origin: Vec3,
    pub mile: &'a Mile,
    pub finds: &'a Finds,
    built: &'a Built,
}

impl Default for Road {
    fn default() -> Self {
        Self::new(miles::all())
    }
}

impl Road {
    pub fn new(miles: Vec<Mile>) -> Self {
        assert!(!miles.is_empty());
        let miles: Vec<_> = miles.into_iter().map(Built::new).collect();
        let mut starts = vec![Vec3::ZERO];
        for mile in &miles {
            starts.push(*starts.last().unwrap() + mile.end());
        }
        let finds = miles.iter().map(|_| Finds::default()).collect();
        Self {
            miles,
            starts,
            finds,
            lap: None,
            joined: None,
        }
    }

    /// The race track. Whatever goes by places works as on the long road, and `s` wraps round.
    /// Whatever goes by miles (`placed`, `index_at`) finds nothing there.
    pub fn track() -> Self {
        Self::only(Arc::new(Lap::new()))
    }

    fn only(lap: Arc<Lap>) -> Self {
        Self {
            lap: Some(lap),
            ..Self::new(vec![miles::yardstick()])
        }
    }

    pub fn lap(&self) -> Option<&Lap> {
        self.lap.as_deref()
    }

    /// How many different miles there are.
    pub fn len(&self) -> usize {
        self.miles.len()
    }

    pub fn is_empty(&self) -> bool {
        self.miles.is_empty()
    }

    pub fn placed(&self, index: i64) -> Placed<'_> {
        let n = self.miles.len() as i64;
        let (lap, i) = (index.div_euclid(n), index.rem_euclid(n) as usize);
        Placed {
            index,
            origin: self.starts[self.miles.len()] * lap as f32 + self.starts[i],
            mile: &self.miles[i].mile,
            finds: &self.finds[i],
            built: &self.miles[i],
        }
    }

    /// How hard it storms there, 0 to 1. It belongs to the place, so everybody meets the same storm.
    pub fn storm(&self, s: f32) -> f32 {
        let index = self.index_at(s);
        self.placed(index).built.storm(s - index as f32 * MILE)
    }

    /// Whether the grass beside the road is kept short there.
    pub fn mown(&self, s: f32) -> bool {
        self.placed(self.index_at(s)).mile.mown
    }

    /// How deep in a puddle a place is, 0 to 1.
    pub fn puddle(&self, s: f32, lateral: f32) -> f32 {
        let index = self.index_at(s);
        let s = s - index as f32 * MILE;
        let puddles = self.placed(index).built.puddles().iter();
        puddles.map(|p| p.depth(s, lateral)).fold(0.0, f32::max)
    }

    /// Which mile this distance is in.
    pub fn index_at(&self, s: f32) -> i64 {
        (s / MILE).floor() as i64
    }

    /// A place for people to read: "Mile 2, 255 m from its start".
    pub fn name_of(&self, s: f32) -> String {
        if let Some(lap) = &self.lap {
            return format!(
                "The race track, {:.0} m from the start line",
                s.rem_euclid(lap.length())
            );
        }
        let index = self.index_at(s);
        let name = &self.placed(index).mile.name;
        format!("{name}, {:.0} m from its start", s - index as f32 * MILE)
    }

    /// Which mile this place is in: each has the whole strip of land from its start to its end.
    pub fn index_of(&self, z: f32) -> i64 {
        let lap_z = self.starts[self.miles.len()].z;
        let lap = (z / lap_z).floor();
        let within = z - lap * lap_z;
        let i = (1..self.miles.len())
            .take_while(|&i| within <= self.starts[i].z)
            .count();
        lap as i64 * self.miles.len() as i64 + i as i64
    }

    pub fn at(&self, s: f32) -> Frame {
        if let Some(lap) = &self.lap {
            return lap.at(s);
        }
        let placed = self.placed(self.index_at(s));
        let mut frame = placed.built.at(s - placed.index as f32 * MILE);
        frame.pos += placed.origin;
        frame
    }

    /// The place `lateral` metres right of the road's middle, on the ground.
    pub fn beside(&self, s: f32, lateral: f32) -> Vec3 {
        let frame = self.at(s);
        let flat = Vec3::new(frame.right.x, 0.0, frame.right.z).normalize();
        let p = frame.pos + flat * lateral;
        Vec3::new(p.x, self.ground(p.x, p.z).height, p.z)
    }

    /// Distance along the road, and metres to the right of its middle.
    pub fn nearest(&self, x: f32, z: f32) -> (f32, f32) {
        if let Some(lap) = &self.lap {
            return lap.nearest(x, z);
        }
        let placed = self.placed(self.index_of(z));
        let (s, lateral) = placed
            .built
            .nearest(x - placed.origin.x, z - placed.origin.z);
        (s + placed.index as f32 * MILE, lateral)
    }

    pub fn ground(&self, x: f32, z: f32) -> Ground {
        if let Some(lap) = &self.lap {
            return lap.ground(x, z);
        }
        let placed = self.placed(self.index_of(z));
        let Some(joined) = &self.joined else {
            return self.mile_ground(&placed, x, z);
        };
        let other = || self.mile_ground(&placed, x, z);
        let round = self.round(&placed);
        let ground = joined.ground(x, z, round, other).unwrap_or_else(other);
        let Some(side) = &joined.side else {
            return ground;
        };
        let lower = Ground {
            height: ground.height - round.y,
            ..ground
        };
        let from_long = || -placed.lateral(x, z);
        let own = Vec2::new(x - round.x, z - round.z);
        let height = |p: Vec2| self.height(p.x + round.x, p.y + round.z) - round.y;
        let ground = side.ground(own, lower, from_long, height);
        Ground {
            height: ground.height + round.y,
            ..ground
        }
    }

    fn mile_ground(&self, placed: &Placed, x: f32, z: f32) -> Ground {
        let mut ground = placed
            .built
            .ground(x - placed.origin.x, z - placed.origin.z);
        ground.height += placed.origin.y;
        ground.s += placed.index as f32 * MILE;
        ground
    }

    /// Only the height: about a third of the work of `ground`.
    pub fn height(&self, x: f32, z: f32) -> f32 {
        if let Some(lap) = &self.lap {
            return lap.height(x, z);
        }
        let placed = self.placed(self.index_of(z));
        let other = || {
            let origin = placed.origin;
            origin.y + placed.built.height(x - origin.x, z - origin.z)
        };
        let Some(joined) = &self.joined else {
            return other();
        };
        let round = self.round(&placed);
        let land = joined.height(x, z, round, other).unwrap_or_else(other);
        joined.side.as_ref().map_or(land, |side| {
            let own = Vec2::new(x - round.x, z - round.z);
            let from_long = || -placed.lateral(x, z);
            round.y + side.height(own, land - round.y, from_long)
        })
    }

    /// The solid things whose surface is within `reach` of a place, seen from above.
    pub fn solids_near(&self, x: f32, z: f32, reach: f32, out: &mut Vec<Solid>) {
        out.clear();
        // A lap has none of a mile's posts and trees, but rails of its own.
        if let Some(lap) = self.lap() {
            return lap.solids_near(x, z, reach, out);
        }
        for index in self.index_of(z + reach)..=self.index_of(z - reach) {
            let placed = self.placed(index);
            let local = Vec2::new(x - placed.origin.x, z - placed.origin.z);
            placed.built.solids_near(local, reach, |solid| {
                out.push(Solid {
                    a: solid.a + placed.origin,
                    b: solid.b + placed.origin,
                    ..solid
                });
            });
        }
        self.lap_solids(x, z, reach, out);
    }
}

impl<'a> Placed<'a> {
    /// Everything standing in this mile, in its own coordinates: add `origin`.
    pub fn props(&self) -> &'a [Prop] {
        self.built.props()
    }

    /// `s` in these is from the start of this mile.
    pub fn puddles(&self) -> &'a [Puddle] {
        self.built.puddles()
    }

    /// The front of each guard rail, as a line on the ground, in its own coordinates.
    pub fn rail_lines(&self) -> Vec<Vec<Vec3>> {
        self.built.rail_lines()
    }

    /// Its poles, fences and walls, in its own coordinates.
    pub fn rows(&self) -> Vec<Row> {
        self.built.rows()
    }

    /// Where places in the world are beside a gravel drive of this mile: metres to the right of its
    /// middle, and past its end. `None` if it has none near any of them.
    pub fn beside_drive(&self, places: impl Iterator<Item = Vec2>) -> Option<Vec<Vec2>> {
        let origin = Vec2::new(self.origin.x, self.origin.z);
        let places: Vec<_> = places.map(|p| p - origin).collect();
        self.built.beside_drive(&places)
    }

    /// Metres to the right of the road's middle, for a place in the world.
    pub fn lateral(&self, x: f32, z: f32) -> f32 {
        self.built.nearest(x - self.origin.x, z - self.origin.z).1
    }

    /// The far end, in its own coordinates.
    pub fn end(&self) -> Vec3 {
        self.built.end()
    }

    /// The still water's height in the world, where this mile has any.
    pub fn water(&self) -> Option<f32> {
        self.mile.water.map(|y| y + self.origin.y)
    }
}
