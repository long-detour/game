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
    let count = webps.len() as u32;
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
