//! What's written there: over the door, at the road, and on the board with the prices.

use super::house::signs;
use crate::{
    lettering::{Plate, Point},
    roadside::Parts,
};
use bevy::{
    asset::RenderAssetUsages,
    image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

const SIZE: (usize, usize) = (1024, 512);
/// Each on the picture, in pixels.
const FACES: [(Point, Point); 3] = [
    ((0.0, 0.0), (1024.0, 176.0)),
    ((0.0, 190.0), (500.0, 426.0)),
    ((520.0, 190.0), (1010.0, 423.0)),
];
const AMBER: [f32; 3] = [1.0, 0.42, 0.10];
const PALE: [f32; 3] = [1.0, 0.82, 0.55];
const TEAL: [f32; 3] = [0.003, 0.022, 0.022];
const BOARD: [f32; 3] = [0.0018, 0.0022, 0.0020];

pub fn picture() -> Image {
    let mut plate = Plate::new(SIZE.0, SIZE.1);
    plate.round_box((0.0, 0.0), (1024.0, 180.0), 0.0, BOARD);
    plate.text("HALFWAY", 512.0, 30.0, 118.0, AMBER);
    plate.round_box((0.0, 186.0), (504.0, 430.0), 0.0, TEAL);
    plate.text("HALFWAY", 250.0, 214.0, 62.0, PALE);
    plate.text("COFFEE", 250.0, 316.0, 80.0, AMBER);
    plate.round_box((516.0, 186.0), (1024.0, 430.0), 0.0, BOARD);
    for (i, line) in ["COFFEE  1", "WAFFLES  2", "SOUP  3", "MORE ROAD  FREE"]
        .iter()
        .enumerate()
    {
        plate.text(line, 765.0, 206.0 + 54.0 * i as f32, 32.0, PALE);
    }
    let (bytes, levels) = plate.into_mips();
    let mut image = Image::new_uninit(
        Extent3d {
            width: SIZE.0 as u32,
            height: SIZE.1 as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.data = Some(bytes);
    image.texture_descriptor.mip_level_count = levels;
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: 8,
        ..default()
    });
    image
}

pub fn faces() -> Mesh {
    let mut parts = Parts::default();
    for (place, half, which) in signs() {
        let first = parts.uvs.len();
        parts.face(place, half, 0.0, FACES[which]);
        // `face` counts on the roadside's square sheet.
        for uv in &mut parts.uvs[first..] {
            uv[1] *= SIZE.0 as f32 / SIZE.1 as f32;
        }
    }
    parts.mesh()
}
