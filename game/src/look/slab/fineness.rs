//! How fine the grid is, tile by tile.

use crate::look::ground::TILE;
use bevy::platform::collections::HashMap;
use road::Road;

/// Into how many parts a tile is cut along each side: more near the road.
pub struct Fineness<'a> {
    pub road: &'a Road,
    /// How far the middle of each tile is from the road.
    pub sides: HashMap<(i32, i32), f32>,
}

impl Fineness<'_> {
    pub fn of(&mut self, i: i32, j: i32) -> i32 {
        let side = *self.sides.entry((i, j)).or_insert_with(|| {
            let (x, z) = ((i as f32 + 0.5) * TILE, (j as f32 + 0.5) * TILE);
            super::side::off_road(self.road, x, z)
        });
        if side < 75.0 {
            4
        } else if side < 230.0 {
            2
        } else {
            1
        }
    }
}
