//! Where the dog waits for somebody to come by.

use bevy::math::{Quat, Vec3};
use road::{HALF_WIDTH, Kind, MILE, Road};

/// In every mile: beside a bench if there is one, or else past the sign.
pub fn home(road: &Road, mile: i64) -> Vec3 {
    let placed = road.placed(mile);
    let bench = placed.props().iter().find(|prop| prop.kind == Kind::Bench);
    let at = match bench {
        Some(bench) => {
            let at = placed.origin + bench.pos;
            at + Quat::from_rotation_y(bench.yaw) * Vec3::new(1.5, 0.0, 0.5)
        }
        None => {
            let from = mile as f32 * MILE + 60.0;
            let mut solids = Vec::new();
            let free = |s: &f32| {
                let at = road.beside(*s, HALF_WIDTH + 1.6);
                solids.clear();
                road.solids_near(at.x, at.z, 1.5, &mut solids);
                solids.is_empty()
            };
            let s = (0..30).map(|i| from + 6.0 * i as f32).find(free);
            road.beside(s.unwrap_or(from), HALF_WIDTH + 1.6)
        }
    };
    at.with_y(road.height(at.x, at.z))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::TheRoad;

    #[test]
    fn every_mile_has_a_place_for_it() {
        let road = TheRoad::default().0;
        for mile in 0..road.len() as i64 {
            let at = home(&road, mile);
            let (s, lateral) = (road.nearest(at.x, at.z).0, 2.0);
            assert_eq!(road.index_at(s), mile);
            assert!(at.distance(road.beside(s, 0.0)) > lateral, "on the road");
        }
    }
}
