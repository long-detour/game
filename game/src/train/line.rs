//! Where the rails lie: along the far shore of a mile with water, all on one level.

use bevy::math::Vec3;
use road::Road;

/// Metres the rails are above the water.
pub const HIGH: f32 = 6.5;
/// Metres from one place looked at to the next, along the mile, and across it.
const STEP: f32 = 15.0;
const ACROSS: f32 = 6.0;
/// The farthest shore, metres from the road.
const FAR: f32 = 1000.0;
/// How many places the line is smoothed over, each way.
const SOFT: usize = 7;
/// Shorter than this it isn't worth a train, metres.
const SHORT: f32 = 700.0;

#[derive(Clone, Debug)]
pub struct Line {
    /// In the order one drives, counted from where the mile begins.
    pub places: Vec<Vec3>,
    /// How far each is along the line, metres.
    along: Vec<f32>,
}

/// Where the ground comes out of the water again, that far from the road at `z`.
fn shore(road: &Road, from: Vec3, side: f32, water: f32) -> Option<f32> {
    let mut wet = false;
    for i in 1..(FAR / ACROSS) as i32 {
        let x = from.x + side * i as f32 * ACROSS;
        let high = road.height(x, from.z) - water;
        wet |= high < 0.0;
        if wet && high > HIGH - 1.5 {
            return Some(x);
        }
    }
    None
}

/// Bends that a train could take. Past each end it's taken to go on as it came.
fn soften(places: &mut [Vec3]) {
    let rough: Vec<f32> = places.iter().map(|p| p.x).collect();
    let last = rough.len() as i32 - 1;
    let at = |i: i32| {
        let (end, inside) = (i.clamp(0, last), if i < 0 { -i } else { 2 * last - i });
        if i == end {
            rough[i as usize]
        } else {
            2.0 * rough[end as usize] - rough[inside.clamp(0, last) as usize]
        }
    };
    for (i, place) in places.iter_mut().enumerate() {
        let (i, k) = (i as i32, SOFT as i32);
        place.x = (i - k..=i + k).map(at).sum::<f32>() / (2 * k + 1) as f32;
    }
}

impl Line {
    /// The one of a mile, if it has water with a shore beyond.
    pub fn find(road: &Road, mile: i64) -> Option<Self> {
        let placed = road.placed(mile);
        let water = placed.water()?;
        let (from, to) = (placed.origin, placed.origin + placed.end());
        let count = ((from.z - to.z) / STEP) as i32;
        let side = |side: f32| {
            let mut found = vec![];
            let mut s = mile as f32 * road::MILE;
            for i in 0..count {
                let z = from.z - i as f32 * STEP;
                // The road at that place: it only ever goes on along -Z.
                while road.at(s).pos.z > z {
                    s += 2.0;
                }
                match shore(road, road.at(s).pos.with_z(z), side, water) {
                    Some(x) => found.push(Vec3::new(x, water + HIGH, z)),
                    None if found.len() < 20 => found.clear(),
                    None => break,
                }
            }
            found
        };
        let rough = [-1.0, 1.0].map(side);
        let mut places = rough.into_iter().max_by_key(Vec::len)?;
        for _ in 0..3 {
            soften(&mut places);
        }
        if places.len() < 2 {
            return None;
        }
        for place in &mut places {
            *place -= placed.origin;
        }
        let mut long = 0.0;
        let mut along = vec![0.0];
        for pair in places.windows(2) {
            long += pair[0].distance(pair[1]);
            along.push(long);
        }
        (long > SHORT).then_some(Self { places, along })
    }

    pub fn long(&self) -> f32 {
        self.along[self.along.len() - 1]
    }

    /// The place so many metres along it.
    pub fn at(&self, along: f32) -> Vec3 {
        let along = along.clamp(0.0, self.long());
        let i = self.along.partition_point(|a| *a <= along);
        let i = i.clamp(1, self.places.len() - 1);
        let (a, b) = (self.along[i - 1], self.along[i]);
        self.places[i - 1].lerp(self.places[i], (along - a) / (b - a))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_lakes_have_one_and_it_is_smooth() {
        let road = Road::default();
        let mut lines = 0;
        for mile in 0..road.len() as i64 {
            let Some(line) = Line::find(&road, mile) else {
                assert!(road.placed(mile).water().is_none(), "mile {mile} has none");
                continue;
            };
            lines += 1;
            println!("mile {}: {:.0} m of rails", mile + 1, line.long());
            let origin = road.placed(mile).origin;
            for i in 0..(line.long() / 12.0) as i32 - 2 {
                let [a, b, c] = [0.0, 12.0, 24.0].map(|d| line.at(i as f32 * 12.0 + d));
                let bend = (b - a).angle_between(c - b).to_degrees();
                assert!(bend < 7.0, "{bend} degrees at {i}");
                let lies = road.height(a.x + origin.x, a.z + origin.z) - a.y - origin.y;
                assert!(
                    (-14.0..9.0).contains(&lies),
                    "the ground is {lies} m over it"
                );
            }
        }
        assert!(lines >= 2);
    }
}
