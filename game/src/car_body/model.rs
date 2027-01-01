//! A car made by an artist, as `tools/car.py` packs it into `assets/car/`: one mesh for each of our
//! materials, in the car's own frame. So it bends, gets dirty and lights up like one made in code.
//!
//! `LONG_DETOUR_CAR=ours`, or `?car=ours` in the browser, has the coupe made in code instead.

use super::{coupe::Shapes, shape::Shape};
use crate::beside::asset;
use bevy::prelude::*;

/// Where its wheels are, when the car's physics has them at `Wheel::centre`.
#[derive(Clone, Copy)]
pub struct Stance {
    /// So many times as far from the middle.
    pub wide: f32,
    /// Its wheels are larger: their middle is this much higher, metres.
    pub lift: f32,
}

impl Stance {
    pub const OURS: Self = Self {
        wide: 1.0,
        lift: 0.0,
    };
    const CONCEPT: Self = Self {
        wide: 1.19,
        lift: 0.03,
    };

    pub fn place(self, centre: Vec3) -> Vec3 {
        centre * Vec3::new(self.wide, 1.0, 1.0) + Vec3::Y * self.lift
    }
}

pub struct Model {
    pub shapes: Shapes,
    /// Tyre and rim, looking to the right.
    pub wheel: (Shape, Shape),
    pub stance: Stance,
}

/// Whether your car is the artist's.
pub fn chosen() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::prelude::*;
        #[wasm_bindgen]
        extern "C" {
            #[wasm_bindgen(js_name = longDetourCar)]
            fn car() -> bool;
        }
        car()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::env::var("LONG_DETOUR_CAR").as_deref() != Ok("ours")
    }
}

/// Reads what's packed, from its start to its end.
struct Packed(&'static [u8]);

impl Packed {
    fn take<const N: usize>(&mut self) -> [u8; N] {
        let (now, rest) = self.0.split_first_chunk().expect("the model is cut off");
        self.0 = rest;
        *now
    }

    fn many<const N: usize, T>(&mut self, count: usize, read: impl Fn([u8; N]) -> T) -> Vec<T> {
        (0..count).map(|_| read(self.take())).collect()
    }

    fn three(&mut self) -> Vec3 {
        Vec3::from_array(std::array::from_fn(|_| f32::from_le_bytes(self.take())))
    }

    /// Its corners lie in a box, 0 to 65535 along each side. Each has one of the looks, which are
    /// colours as in `shape.rs`, and how open to the light it is.
    fn shape(&mut self) -> Shape {
        let [corners, indices, looks] =
            std::array::from_fn(|_| u32::from_le_bytes(self.take()) as usize);
        let (low, size) = (self.three(), self.three());
        let looks = self.many(looks * 4, f32::from_le_bytes);
        let positions = self.many(corners * 3, |b| f32::from(u16::from_le_bytes(b)) / 65535.0);
        let normals = self.many(corners * 3, |b| f32::from(i16::from_le_bytes(b)) / 32767.0);
        let which = self.many(corners, |[i]| usize::from(i));
        let open = self.many(corners, |[open]| f32::from(open) / 255.0);
        let colours = which.iter().zip(open).map(|(&i, open)| {
            let look = &looks[i * 4..][..4];
            [look[0], look[1], look[2], look[3] - (1.0 - open)]
        });
        let corner = |p: &[f32; 3]| (low + size * Vec3::from(*p)).to_array();
        Shape {
            positions: positions.as_chunks().0.iter().map(corner).collect(),
            normals: normals.as_chunks().0.to_vec(),
            colours: colours.collect(),
            indices: self.many(indices, u32::from_le_bytes),
            ..default()
        }
    }
}

pub fn concept() -> Model {
    let mut packed = Packed(asset!("car/concept.bin"));
    // The order is that of MESHES in tools/car.py.
    let [paint, chrome, matte, glass, lens, bulbs, amber, tyre, rim] =
        std::array::from_fn(|_| packed.shape());
    Model {
        shapes: Shapes {
            paint,
            chrome,
            matte,
            glass,
            lens,
            bulbs,
            amber,
            ..default()
        },
        wheel: (tyre, rim),
        stance: Stance::CONCEPT,
    }
}
