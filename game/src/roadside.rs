//! What stands at the roadside: the mile's sign, bend signs, posts, guard rails and the bench.
//! `crates/road` says where; here is how they look. Each mile's things are two meshes.

mod parts;
mod sheet;
mod things;

use self::{
    parts::Parts,
    sheet::{SHEET, draw_sheet},
};
use crate::{
    drive::{Drive, DriveSet},
    world::TheRoad,
};
use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use road::{Kind, Placed};

fn build(mile: &Placed) -> (Mesh, Mesh) {
    let (mut solid, mut faces) = (Parts::default(), Parts::default());
    for line in mile.rail_lines() {
        let middle = mile.origin + line[line.len() / 2];
        // `rail_lines` run along the road: which side of it are they on?
        let lateral = mile.lateral(middle.x, middle.z);
        things::rail(&mut solid, &line, lateral.signum());
    }
    for prop in mile.props() {
        let place =
            Transform::from_translation(prop.pos).with_rotation(Quat::from_rotation_y(prop.yaw));
        let (solid, faces) = (&mut solid, &mut faces);
        match prop.kind {
            Kind::MileSign => things::mile_sign(solid, faces, place),
            Kind::BendLeft => things::bend_sign(solid, faces, place, true),
            Kind::BendRight => things::bend_sign(solid, faces, place, false),
            Kind::ChevronLeft => things::chevron(solid, faces, place, true),
            Kind::ChevronRight => things::chevron(solid, faces, place, false),
            Kind::Post => things::post(solid, place),
            Kind::Bench => {
                // It looks out over the edge, away from the road.
                let at = prop.pos + mile.origin;
                let left = mile.lateral(at.x, at.z) < 0.0;
                things::bench(solid, place, if left { 1.0 } else { -1.0 });
            }
            // Plants and rocks are drawn in plants.rs.
            Kind::Pine | Kind::Broadleaf | Kind::Bush | Kind::Rock => {}
        }
    }
    (solid.mesh(), faces.mesh())
}

/// Spawns one mile's roadside, as children of the returned entity.
pub fn spawn(
    commands: &mut Commands,
    mile: &Placed,
    meshes: &mut Assets<Mesh>,
    images: &mut Assets<Image>,
    materials: &mut Assets<StandardMaterial>,
) -> Entity {
    let (solid, faces) = build(mile);
    let (bytes, levels) = draw_sheet(&mile.mile.name, &mile.mile.by).into_mips();
    let mut sheet = Image::new_uninit(
        Extent3d {
            width: SHEET as u32,
            height: SHEET as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    sheet.data = Some(bytes);
    sheet.texture_descriptor.mip_level_count = levels;
    sheet.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::ClampToEdge,
        address_mode_v: ImageAddressMode::ClampToEdge,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: 8,
        ..default()
    });
    let sheet = images.add(sheet);
    commands
        .spawn((
            Name::new(format!("Roadside of {}", mile.mile.name)),
            Transform::from_translation(mile.origin),
            Visibility::default(),
            children![
                (
                    Mesh3d(meshes.add(solid)),
                    MeshMaterial3d(materials.add(StandardMaterial {
                        perceptual_roughness: 0.62,
                        reflectance: 0.4,
                        cull_mode: None,
                        double_sided: true,
                        ..default()
                    })),
                ),
                (
                    Mesh3d(meshes.add(faces)),
                    MeshMaterial3d(materials.add(StandardMaterial {
                        base_color_texture: Some(sheet.clone()),
                        // Reflective sheeting: the low sun is ahead, so faces are in shade, and
                        // it sends the bright sky behind the driver back.
                        emissive: LinearRgba::gray(0.12),
                        emissive_texture: Some(sheet),
                        perceptual_roughness: 0.5,
                        ..default()
                    })),
                ),
            ],
        ))
        .id()
}

pub struct RoadsidePlugin;

impl Plugin for RoadsidePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, keep_near.after(DriveSet));
    }
}

/// Has the miles the car can see, and drops the others.
fn keep_near(
    mut commands: Commands,
    drive: Res<Drive>,
    road: Res<TheRoad>,
    mut there: Local<Vec<(i64, Entity)>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let wanted = road.0.index_at(drive.s - 300.0)..=road.0.index_at(drive.s + 900.0);
    there.retain(|&(index, entity)| {
        let keep = wanted.contains(&index);
        if !keep {
            commands.entity(entity).despawn();
        }
        keep
    });
    for index in wanted {
        if there.iter().all(|t| t.0 != index) {
            let mile = road.0.placed(index);
            let entity = spawn(
                &mut commands,
                &mile,
                &mut meshes,
                &mut images,
                &mut materials,
            );
            there.push((index, entity));
        }
    }
}
