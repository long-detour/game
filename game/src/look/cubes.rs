//! The sky as cubes, for what shines and for what the sky lights: one as it is, without its sunset, or
//! between two.

use super::photo::sampler;
use bevy::{
    asset::RenderAssetUsages,
    image::Image,
    render::render_resource::{
        Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension,
    },
    utils::default,
};

/// Six faces of half floats, each with its mips, as `tools/sky.py` writes them.
pub fn cube(raw: &[u8], size: u32, levels: u32) -> Image {
    let mut image = Image::new_uninit(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 6,
        },
        TextureDimension::D2,
        TextureFormat::Rgba16Float,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.mip_level_count = levels;
    image.data = Some(raw.to_vec());
    image.texture_view_descriptor = Some(TextureViewDescriptor {
        dimension: Some(TextureViewDimension::Cube),
        ..default()
    });
    image.sampler = sampler(false, 1);
    image
}

/// A number of a cube map's, of sixteen bits.
fn float(h: u16) -> f32 {
    let (power, rest) = ((h >> 10) & 31, (h & 1023) as f32 / 1024.0);
    match power {
        0 => rest * 2.0f32.powi(-14),
        _ => (1.0 + rest) * 2.0f32.powi(power as i32 - 15),
    }
}

fn half(x: f32) -> u16 {
    let power = x.max(1e-4).log2().floor().clamp(-14.0, 15.0);
    let rest = (x.max(1e-4) / power.exp2() - 1.0).clamp(0.0, 0.999);
    ((power as i32 + 15) as u16) << 10 | (rest * 1024.0) as u16
}

/// The same cube as it would be under a grey or a night sky: no sunset in it, only where it's
/// lighter and darker.
pub fn grey(raw: &[u8]) -> Vec<u8> {
    raw.as_chunks::<8>()
        .0
        .iter()
        .flat_map(|texel| {
            let part = |i: usize| float(u16::from_le_bytes([texel[i * 2], texel[i * 2 + 1]]));
            let bright = part(0) * 0.3 + part(1) * 0.6 + part(2) * 0.1;
            let bright = bright / (1.0 + bright);
            [0.82 * bright, 0.95 * bright, 1.20 * bright, 1.0].map(half)
        })
        .flat_map(u16::to_le_bytes)
        .collect()
}

/// Two cubes of the same size in one, with `share` of the second.
pub fn between(one: &[u8], other: &[u8], share: f32) -> Vec<u8> {
    let numbers = |raw: &'_ [u8]| -> Vec<f32> {
        let pairs = raw.as_chunks::<2>().0.iter();
        pairs.map(|two| float(u16::from_le_bytes(*two))).collect()
    };
    (numbers(one).iter().zip(numbers(other)))
        .flat_map(|(a, b)| half(a + (b - a) * share).to_le_bytes())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn between_two_cubes_is_the_middle() {
        let raw = |x: f32| half(x).to_le_bytes();
        let read = |raw: Vec<u8>| float(u16::from_le_bytes([raw[0], raw[1]]));
        for (share, goal) in [(0.0, 1.0), (0.5, 2.0), (1.0, 3.0)] {
            let got = read(between(&raw(1.0), &raw(3.0), share));
            assert!((got - goal).abs() < 0.01, "{share}: {got}");
        }
    }
}
