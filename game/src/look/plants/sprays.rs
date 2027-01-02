//! The photographs of leaves and needles that plants share.

use crate::look::photo;
use bevy::prelude::*;

/// The photograph several plants share.
#[derive(Clone)]
pub struct Sprays {
    name: &'static str,
    pub photo: Handle<Image>,
    pub outline: Handle<Image>,
    pub relief: Handle<Image>,
    pub pixels: Vec2,
}

impl Sprays {
    /// From those `known` so far, or unpacked and added to them.
    pub fn shared(
        known: &mut Vec<Self>,
        name: &'static str,
        webp: &[u8],
        relief: &[u8],
        images: &mut Assets<Image>,
    ) -> Self {
        if let Some(there) = known.iter().find(|sprays| sprays.name == name) {
            return there.clone();
        }
        let (mut image, pixels) = photo::atlas(webp, photo::Tiles::plain(2, 2));
        photo::edge_on(&mut image);
        let new = Self {
            name,
            outline: images.add(photo::outline(&image)),
            photo: images.add(image),
            relief: images.add(photo::numbers(relief, photo::Tiles::plain(2, 2))),
            pixels,
        };
        known.push(new.clone());
        new
    }
}
