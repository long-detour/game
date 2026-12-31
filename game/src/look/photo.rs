//! Photographs from `assets/`, unpacked, with the smaller copies (mips) that keep them calm far away.

use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{
        Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension,
    },
};

/// Width, height and RGBA.
pub fn unpack(webp: &[u8]) -> (u32, u32, Vec<u8>) {
    let mut decoder = image_webp::WebPDecoder::new(std::io::Cursor::new(webp)).expect("a WebP");
    let (w, h) = decoder.dimensions();
    let mut data = vec![0; decoder.output_buffer_size().expect("a size")];
    decoder.read_image(&mut data).expect("a whole picture");
    if !decoder.has_alpha() {
        data = data
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[1], p[2], 255])
            .collect();
    }
    (w, h, data)
}

/// The picture at half the size, again and again, all behind each other.
fn with_mips(w: u32, h: u32, data: Vec<u8>, srgb: bool, levels: u32) -> Vec<u8> {
    // Averages are taken of light, not of its square root.
    let to: Vec<u32> = (0..256u32)
        .map(|v| if srgb { v * v } else { v * 255 })
        .collect();
    // Back from light to what's stored, in steps fine enough for the darkest.
    let back: Vec<u8> = (0..4096u32)
        .map(|v| {
            let mean = (v as f32 + 0.5) / 4096.0 * 65025.0;
            if srgb {
                mean.sqrt() as u8
            } else {
                (mean / 255.0) as u8
            }
        })
        .collect();
    let mut all = data;
    all.reserve(all.len() / 3 + 64);
    let (mut from, mut w, mut h) = (0, w as usize, h as usize);
    for _ in 1..levels {
        let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
        let start = all.len();
        for y in 0..nh {
            for x in 0..nw {
                let at = |dx: usize, dy: usize| {
                    from + (((y * 2 + dy).min(h - 1)) * w + (x * 2 + dx).min(w - 1)) * 4
                };
                let four = [at(0, 0), at(1, 0), at(0, 1), at(1, 1)];
                for c in 0..3 {
                    let sum: u32 = four.iter().map(|&i| to[all[i + c] as usize]).sum();
                    all.push(back[((sum / 4) >> 4).min(4095) as usize]);
                }
                let alpha: u32 = four.iter().map(|&i| all[i + 3] as u32).sum();
                all.push((alpha / 4) as u8);
            }
        }
        (from, w, h) = (start, nw, nh);
    }
    all
}

fn sampler(repeat: bool, sharp: u16) -> ImageSampler {
    let mode = if repeat {
        ImageAddressMode::Repeat
    } else {
        ImageAddressMode::ClampToEdge
    };
    ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: mode,
        address_mode_v: mode,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: sharp,
        ..default()
    })
}

/// A square of soft blotches, 64 to a side, that repeats without a seam.
fn soft_noise(size: u32) -> Vec<u8> {
    let cell = |x: u32, y: u32| {
        let mut h = (x % 64).wrapping_mul(0x9E37_79B1) ^ (y % 64).wrapping_mul(0x85EB_CA77);
        h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
        h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
        ((h ^ (h >> 15)) >> 8) as f32 / 16_777_216.0
    };
    let step = size / 64;
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let ease = |t: f32| t * t * (3.0 - 2.0 * t);
            let (u, v) = (
                ease((x % step) as f32 / step as f32),
                ease((y % step) as f32 / step as f32),
            );
            let (i, j) = (x / step, y / step);
            let near = cell(i, j) * (1.0 - u) + cell(i + 1, j) * u;
            let far = cell(i, j + 1) * (1.0 - u) + cell(i + 1, j + 1) * u;
            let value = ((near * (1.0 - v) + far * v) * 255.0) as u8;
            // Alpha is never stored as a square root, so that's where the noise is.
            data.extend([value, value, value, value]);
        }
    }
    data
}

/// Several pictures of one size, behind each other in one texture.
pub fn layers(webps: &[&[u8]], srgb: bool) -> Image {
    let mut data = Vec::new();
    let (mut w, mut h, mut levels) = (0, 0, 0);
    for webp in webps {
        let (iw, ih, pixels) = unpack(webp);
        (w, h) = (iw, ih);
        levels = w.max(h).ilog2() + 1;
        data.extend(with_mips(w, h, pixels, srgb, levels));
    }
    // The last layer is soft noise for the shaders to look up. There has to be one more anyway: in
    // WebGL, wgpu takes a square texture with six layers for a cube map, and then it's all black.
    data.extend(with_mips(w, h, soft_noise(w), srgb, levels));
    let count = webps.len() as u32 + 1;
    debug_assert!(!count.is_multiple_of(6));
    let mut image = image(w, h, count, data, srgb, levels);
    // Pictures are drawn without a graphics card, which this would take minutes.
    let without_card = std::env::args().any(|arg| arg == "--screenshot");
    image.sampler = sampler(true, if without_card { 1 } else { 8 });
    image.texture_view_descriptor = Some(TextureViewDescriptor {
        dimension: Some(TextureViewDimension::D2Array),
        ..default()
    });
    image
}

/// One picture. The atlases have eight squares, so they stop shrinking before those run together.
pub fn atlas(webp: &[u8]) -> (Image, Vec2) {
    let (w, h, data) = unpack(webp);
    let levels = h.ilog2() + 1 - 4;
    let data = with_mips(w, h, data, true, levels);
    let mut image = image(w, h, 1, data, true, levels);
    image.sampler = sampler(false, 1);
    (image, Vec2::new(w as f32, h as f32))
}

/// One picture as it is.
pub fn plain(webp: &[u8]) -> Image {
    let (w, h, data) = unpack(webp);
    let mut image = image(w, h, 1, data, true, 1);
    image.sampler = sampler(false, 1);
    image
}

fn image(w: u32, h: u32, layers: u32, data: Vec<u8>, srgb: bool, levels: u32) -> Image {
    let mut image = Image::new_uninit(
        Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: layers,
        },
        TextureDimension::D2,
        if srgb {
            TextureFormat::Rgba8UnormSrgb
        } else {
            TextureFormat::Rgba8Unorm
        },
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.mip_level_count = levels;
    image.data = Some(data);
    image
}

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

/// The same cube as it would be under a grey or a night sky: no sunset in it, only where it's
/// lighter and darker.
pub fn grey(raw: &[u8]) -> Vec<u8> {
    let float = |h: u16| {
        let (power, rest) = ((h >> 10) & 31, (h & 1023) as f32 / 1024.0);
        match power {
            0 => rest * 2.0f32.powi(-14),
            _ => (1.0 + rest) * 2.0f32.powi(power as i32 - 15),
        }
    };
    let half = |x: f32| {
        let power = x.max(1e-4).log2().floor().clamp(-14.0, 15.0);
        let rest = (x.max(1e-4) / power.exp2() - 1.0).clamp(0.0, 0.999);
        ((power as i32 + 15) as u16) << 10 | (rest * 1024.0) as u16
    };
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
