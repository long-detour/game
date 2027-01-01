//! What people brought to the track: lorries, motorhomes, a tent, a marshal's tower and a light mast.
//! `tools/paddock.py` packs them, from Rowan Park by RCC Design.

use super::{shape::Shape, surface::Stuff};
use crate::beside::asset;
use bevy::math::{Vec2, Vec3};

/// In the file's order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Model {
    Lorry,
    PaleLorry,
    Motorhome,
    PaleMotorhome,
    Tent,
    Tower,
    Mast,
}

pub struct Models(Vec<Shape>);

impl Models {
    pub fn get(&self, model: Model) -> &Shape {
        &self.0[model as usize]
    }

    /// From the file beside the game.
    pub fn load() -> Self {
        Self::read(asset!("track/paddock.bin"))
    }

    fn read(bin: &[u8]) -> Self {
        let long = |at: usize| u32::from_le_bytes(std::array::from_fn(|i| bin[at + i]));
        let short = |at: usize| u16::from_le_bytes([bin[at], bin[at + 1]]);
        let mut at = 4;
        let models = (0..long(0)).map(|_| {
            let (corners, indices) = (long(at) as usize, long(at + 4) as usize);
            let size = f32::from_bits(long(at + 8));
            at += 12;
            let mut shape = Shape::default();
            for at in (0..corners).map(|i| at + i * 16) {
                let place = [0, 2, 4].map(|i| short(at + i) as i16 as f32 / 32767.0 * size);
                let normal = [8, 9, 10].map(|i| bin[at + i] as i8 as f32 / 127.0);
                let uv = [12, 14].map(|i| short(at + i) as f32 / 65535.0 * 8.0);
                shape.places.push(Vec3::from(place));
                shape.normals.push(Vec3::from(normal));
                shape.paints.push([1.0; 3]);
                shape.stuffs.push(match bin[at + 11] {
                    0 => Stuff::Lorry,
                    1 => Stuff::Motorhome,
                    2 => Stuff::Props,
                    _ => Stuff::Wood,
                });
                shape.uvs.push(Vec2::from(uv));
            }
            at += corners * 16;
            shape
                .corners
                .extend((0..indices).map(|i| u32::from(short(at + i * 2))));
            at += indices.next_multiple_of(2) * 2;
            shape
        });
        Self(models.collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// They stand on the ground, are as large as the real ones, and their faces look outwards.
    #[test]
    fn models_are_whole() {
        let models = Models::load();
        assert_eq!(models.0.len(), 7);
        let tall = |model| {
            let places = &models.get(model).places;
            assert!(places.iter().all(|p| p.y > -0.01));
            places.iter().map(|p| p.y).fold(0.0, f32::max)
        };
        assert!((3.0..4.2).contains(&tall(Model::Lorry)));
        assert!((2.4..3.4).contains(&tall(Model::PaleMotorhome)));
        for shape in &models.0 {
            let with = shape.corners.as_chunks::<3>().0.iter().filter(|c| {
                let [p, q, r] = c.map(|i| shape.places[i as usize]);
                (q - p).cross(r - p).dot(shape.normals[c[0] as usize]) >= 0.0
            });
            assert!(with.count() * 10 > shape.triangles() * 9);
        }
    }
}
