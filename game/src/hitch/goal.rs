//! Where hitchhikers go once they're out of your car, if there's something to sit on in the mile
//! they're heading for: the log by a campfire, or a stool at the café.

use super::ride::RIDE;
use crate::{cafe, camp};
use bevy::math::{Vec2, Vec3};
use road::{
    MILE, Road,
    cafe::{DOOR, STOOLS},
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Seat {
    Log,
    Stool,
}

#[derive(Clone, Copy, Debug)]
pub struct Goal {
    pub what: Seat,
    /// Where one stops for it, along the road.
    pub s: f32,
    /// The way there on foot; the last is the ground below the seat.
    way: [Vec3; 5],
    /// What they look at when they sit: the fire, or the counter.
    pub faces: Vec3,
    /// How much higher than a log it is, metres.
    pub high: f32,
}

/// They walk to it from so far along the road, metres.
const NEAR: f32 = 150.0;
/// The one next to the door.
const STOOL: Vec2 = STOOLS[STOOLS.len() - 1];

impl Goal {
    pub fn camp(road: &Road, mile: i64) -> Option<Self> {
        let spot = camp::spot(road, mile)?;
        Some(Self {
            what: Seat::Log,
            s: road.nearest(spot.fire.x, spot.fire.z).0,
            way: [spot.seat(road, 0); 5],
            faces: spot.fire,
            high: 0.0,
        })
    }

    pub fn cafe(road: &Road, mile: i64) -> Option<Self> {
        let there = cafe::place(road, mile)?;
        let door = (DOOR.0 + DOOR.1) / 2.0;
        let at = |x: f32, z: f32| {
            let p = there.transform_point(Vec3::new(x, 0.0, z));
            p.with_y(road.height(p.x, p.z))
        };
        Some(Self {
            what: Seat::Stool,
            s: road.nearest(there.translation.x, there.translation.z).0,
            // To the door, in, round to the stool, and onto it.
            way: [
                at(door, 1.6),
                at(door, -1.0),
                at(door - 0.8, -2.3),
                at(STOOL.x, STOOL.y + 0.55),
                at(STOOL.x, STOOL.y),
            ],
            faces: at(STOOL.x, STOOL.y - 2.0),
            high: cafe::STOOL,
        })
    }

    /// For somebody who gets in at `s`: the café, if that's neither too near nor too far, or the
    /// camp of the mile they're heading for.
    pub fn from(road: &Road, s: f32) -> Option<Self> {
        let mile = road.index_at(s + RIDE);
        let good = |goal: &Self| (RIDE..2.0 * MILE).contains(&(goal.s - s));
        (mile..mile + 2)
            .filter_map(|mile| Self::cafe(road, mile))
            .find(good)
            .or_else(|| Self::camp(road, mile + 1))
    }

    pub fn near(&self, s: f32) -> bool {
        (self.s - s).abs() < NEAR
    }

    pub fn seat(&self) -> Vec3 {
        self.way[self.way.len() - 1]
    }

    /// Where to next, after so many turns.
    pub fn next(&self, turns: usize) -> Vec3 {
        self.way[turns.min(self.way.len() - 1)]
    }

    pub fn last(&self, turns: usize) -> bool {
        turns >= self.way.len()
    }

    /// Whether no car can come where they are, after so many turns.
    pub fn indoors(&self, turns: usize) -> bool {
        self.what == Seat::Stool && turns > 1
    }
}
