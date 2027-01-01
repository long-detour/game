//! What stands at the roadside: the mile's sign, bend signs, posts, cones, guard rails and the bench.
//! `crates/road` says where; here is how they look. What stands fast is two meshes for
//! each mile; what a car knocks over is in `knocked.rs`.

mod kinds;
mod knocked;
mod lighthouse;
mod parts;
mod sheet;
mod things;

use self::{
    knocked::{KnockedPlugin, Looks},
    sheet::{SHEET, draw_sheet},
};
pub use self::{
    lighthouse::{LAMP, PANE, WINDOWS, on_wall},
    parts::Parts,
};
use crate::{
    drive::{Drive, DriveSet},
    lettering::Plate,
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
        things::reflectors(&mut solid, &line, lateral.signum());
    }
    for prop in mile.props() {
        let place =
            Transform::from_translation(prop.pos).with_rotation(Quat::from_rotation_y(prop.yaw));
        let (solid, faces) = (&mut solid, &mut faces);
        match prop.kind {
            Kind::Lighthouse => lighthouse::tower(solid, place),
            Kind::MileSign => things::mile_sign(solid, faces, place),
            Kind::Bench => {
                // It looks out over the edge, away from the road.
                let at = prop.pos + mile.origin;
                let left = mile.lateral(at.x, at.z) < 0.0;
                things::bench(solid, place, if left { 1.0 } else { -1.0 });
            }
            // They can be knocked over: knocked.rs.
            Kind::BendLeft
            | Kind::BendRight
            | Kind::ChevronLeft
            | Kind::ChevronRight
            | Kind::Post
            | Kind::Detour
            | Kind::Cone => {}
            // cafe.rs.
            Kind::Cafe => {}
            // Plants and rocks are drawn in plants.rs.
            Kind::Pine | Kind::Broadleaf | Kind::Bush | Kind::Rock => {}
        }
    }
    (solid.mesh(), faces.mesh())
}

/// A mile's roadside on its way, a step a frame: all at once it held the picture up for 80 ms.
enum Work {
    Drawn(Plate),
    /// The signs' picture with its smaller sizes, and how many there are.
    Pictured(Vec<u8>, u32),
}

impl Work {
    fn begin(mile: &Placed) -> Self {
        Self::Drawn(draw_sheet(&mile.mile.name, &mile.mile.by))
    }

    fn pictured(self) -> (Vec<u8>, u32) {
        match self {
            Self::Drawn(plate) => plate.into_mips(),
            Self::Pictured(bytes, levels) => (bytes, levels),
        }
    }
}

/// Spawns one mile's roadside, as children of the returned entity.
fn spawn(
    commands: &mut Commands,
    mile: &Placed,
    (bytes, levels): (Vec<u8>, u32),
    meshes: &mut Assets<Mesh>,
    images: &mut Assets<Image>,
    materials: &mut Assets<StandardMaterial>,
    looks: &mut Option<Looks>,
) -> Entity {
    let (solid, faces) = build(mile);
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
    let sheet = materials.add(StandardMaterial {
        base_color_texture: Some(sheet.clone()),
        // Reflective sheeting: the low sun is ahead, so faces are in shade, and it sends the bright
        // sky behind the driver back.
        emissive: LinearRgba::gray(0.12),
        emissive_texture: Some(sheet),
        perceptual_roughness: 0.5,
        ..default()
    });
    let looks = looks.get_or_insert_with(|| Looks::new(meshes, materials));
    commands
        .spawn((
            Name::new(format!("Roadside of {}", mile.mile.name)),
            Transform::from_translation(mile.origin),
            Visibility::default(),
        ))
        .with_children(|here| {
            here.spawn((
                Mesh3d(meshes.add(solid)),
                MeshMaterial3d(materials.add(StandardMaterial {
                    perceptual_roughness: 0.62,
                    reflectance: 0.4,
                    cull_mode: None,
                    double_sided: true,
                    ..default()
                })),
            ));
            here.spawn((Mesh3d(meshes.add(faces)), MeshMaterial3d(sheet.clone())));
            looks.put_up(here, mile, &sheet);
        })
        .id()
}

pub struct RoadsidePlugin;

impl Plugin for RoadsidePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(KnockedPlugin)
            .add_systems(Update, keep_near.after(DriveSet));
    }
}

/// The miles that stand there, and the next one on its way.
#[derive(Default)]
struct Near {
    there: Vec<(i64, Entity)>,
    work: Option<(i64, Work)>,
}

/// Has the miles the car can see, and drops the others.
fn keep_near(
    mut commands: Commands,
    drive: Res<Drive>,
    road: Res<TheRoad>,
    (mut near, mut looks): (Local<Near>, Local<Option<Looks>>),
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Near { there, work } = &mut *near;
    let wanted = road.0.index_at(drive.s - 300.0)..=road.0.index_at(drive.s + 900.0);
    there.retain(|&(index, entity)| {
        let keep = wanted.contains(&index);
        if !keep {
            commands.entity(entity).despawn();
        }
        keep
    });
    // Where it starts, everything stands there at once; later there's time, 900 m of it.
    let hurry = there.is_empty();
    for index in wanted {
        if there.iter().any(|t| t.0 == index) {
            continue;
        }
        let mile = road.0.placed(index);
        let begun = work.take().filter(|w| w.0 == index).map(|w| w.1);
        let pictured = match begun {
            Some(Work::Pictured(bytes, levels)) => (bytes, levels),
            begun if hurry => begun.unwrap_or_else(|| Work::begin(&mile)).pictured(),
            begun => {
                let next = match begun {
                    None => Work::begin(&mile),
                    Some(begun) => {
                        let (bytes, levels) = begun.pictured();
                        Work::Pictured(bytes, levels)
                    }
                };
                *work = Some((index, next));
                return;
            }
        };
        let (meshes, images, materials) = (&mut meshes, &mut images, &mut materials);
        let entity = spawn(
            &mut commands,
            &mile,
            pictured,
            meshes,
            images,
            materials,
            &mut looks,
        );
        there.push((index, entity));
    }
}
