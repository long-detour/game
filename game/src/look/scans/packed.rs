//! Reads what `tools/scan.py` packs.
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

/// The models in one of `tools/scan.py`'s files.
pub(in crate::look) fn models(bin: &[u8]) -> Vec<Mesh> {
    let long = |at: usize| u32::from_le_bytes(std::array::from_fn(|i| bin[at + i])) as usize;
    let short = |at: usize| u16::from_le_bytes([bin[at], bin[at + 1]]);
    let mut at = 4;
    (0..long(0))
        .map(|_| {
            let (corners, indices) = (long(at), long(at + 4));
            let half = f32::from_bits(long(at + 8) as u32);
            at += 20;
            let each = || (0..corners).map(|i| at + i * 16);
            let places =
                each().map(|at| [0, 2, 4].map(|i| short(at + i) as i16 as f32 / 32767.0 * half));
            let normals = each().map(|at| [8, 9, 10].map(|i| bin[at + i] as i8 as f32 / 127.0));
            let uvs = each().map(|at| [12, 14].map(|i| short(at + i) as f32 / 65535.0 * 4.0));
            let mut mesh = Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::RENDER_WORLD,
            )
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, places.collect::<Vec<_>>())
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals.collect::<Vec<_>>())
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs.collect::<Vec<_>>());
            // A plant is darker at its foot and within: its shade is in the three bytes that the others leave empty.
            let shade = |at: usize| [6, 7, 11].map(|i| bin[at + i] as f32 / 255.0);
            if each().any(|at| shade(at) != [0.0; 3]) {
                let shades = each().map(shade).map(|[r, g, b]| [r, g, b, 1.0]);
                mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, shades.collect::<Vec<_>>());
            }
            at += corners * 16;
            mesh.insert_indices(Indices::U16(
                (0..indices).map(|i| short(at + i * 2)).collect(),
            ));
            at += indices.next_multiple_of(2) * 2;
            mesh
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::beside::asset;

    #[test]
    fn a_scan_has_its_models() {
        let all = models(asset!("scans/rock_moss_set_01.bin"));
        assert_eq!(all.len(), 12);
        for mesh in all {
            let corners = mesh.count_vertices();
            let most = mesh.indices().unwrap().iter().max().unwrap();
            assert_eq!(most + 1, corners);
        }
    }
}
