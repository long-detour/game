//! What stands at the roadside: the mile's sign, bend signs, posts, guard rails and the bench.
//! `crates/road` says where; here is how they look. Each mile's things are two meshes.

use crate::{
    drive::{Drive, DriveSet},
    lettering::{Plate, Point, text_width},
    world::TheRoad,
};
use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use road::{Kind, Placed};

const STEEL: [f32; 3] = [0.42, 0.43, 0.44];
const WOOD: [f32; 3] = [0.17, 0.105, 0.06];
const WHITE: [f32; 3] = [0.72, 0.71, 0.67];
const GREEN: [f32; 3] = [0.006, 0.105, 0.045];
const YELLOW: [f32; 3] = [0.80, 0.45, 0.02];
const BLACK: [f32; 3] = [0.012, 0.012, 0.012];

/// Every sign face of a mile is on one square picture.
const SHEET: usize = 1024;

/// A mesh being put together; `turn` and `at` place what's added.
#[derive(Default)]
struct Parts {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    colours: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl Parts {
    fn quad(&mut self, place: Transform, corners: [Vec3; 4], uvs: [[f32; 2]; 4], colour: [f32; 3]) {
        let first = self.positions.len() as u32;
        let normal = (corners[1] - corners[0]).cross(corners[3] - corners[0]);
        let normal = place.rotation * normal.normalize();
        for (corner, uv) in corners.into_iter().zip(uvs) {
            self.positions.push(place.transform_point(corner).into());
            self.normals.push(normal.into());
            self.uvs.push(uv);
            self.colours.push([colour[0], colour[1], colour[2], 1.0]);
        }
        let quad = [0, 1, 2, 0, 2, 3];
        self.indices.extend(quad.map(|i| first + i));
    }

    fn block(&mut self, place: Transform, from: Vec3, to: Vec3, colour: [f32; 3]) {
        let v = |x: u8, y: u8, z: u8| {
            let pick = |high, a, b| if high == 1 { b } else { a };
            Vec3::new(
                pick(x, from.x, to.x),
                pick(y, from.y, to.y),
                pick(z, from.z, to.z),
            )
        };
        for corners in [
            [v(0, 0, 1), v(1, 0, 1), v(1, 1, 1), v(0, 1, 1)],
            [v(1, 0, 0), v(0, 0, 0), v(0, 1, 0), v(1, 1, 0)],
            [v(1, 0, 1), v(1, 0, 0), v(1, 1, 0), v(1, 1, 1)],
            [v(0, 0, 0), v(0, 0, 1), v(0, 1, 1), v(0, 1, 0)],
            [v(0, 1, 1), v(1, 1, 1), v(1, 1, 0), v(0, 1, 0)],
            [v(0, 0, 0), v(1, 0, 0), v(1, 0, 1), v(0, 0, 1)],
        ] {
            self.quad(place, corners, [[0.0; 2]; 4], colour);
        }
    }

    /// A flat shape facing +Z, cut from the sheet; `outline` in metres, and in the sheet's pixels.
    fn face(&mut self, place: Transform, half: Vec2, z: f32, on_sheet: (Point, Point)) {
        let ((u0, v0), (u1, v1)) = on_sheet;
        let uv = |u: f32, v: f32| [u / SHEET as f32, v / SHEET as f32];
        self.quad(
            place,
            [
                Vec3::new(-half.x, -half.y, z),
                Vec3::new(half.x, -half.y, z),
                Vec3::new(half.x, half.y, z),
                Vec3::new(-half.x, half.y, z),
            ],
            [uv(u0, v1), uv(u1, v1), uv(u1, v0), uv(u0, v0)],
            [1.0; 3],
        );
    }

    fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colours)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}

// Where each face is on the sheet, in pixels.
const MILE_FACE: (Point, Point) = ((0.0, 0.0), (1024.0, 640.0));
const BEND_LEFT: (Point, Point) = ((0.0, 660.0), (300.0, 960.0));
const BEND_RIGHT: (Point, Point) = ((320.0, 660.0), (620.0, 960.0));
const CHEVRON_LEFT: (Point, Point) = ((640.0, 660.0), (820.0, 885.0));
const CHEVRON_RIGHT: (Point, Point) = ((840.0, 660.0), (1020.0, 885.0));

fn draw_sheet(name: &str, by: &str) -> Plate {
    let mut sheet = Plate::new(SHEET, SHEET);

    // Bare metal shows at the rounded corners, so it's drawn as white edge first.
    sheet.round_box((0.0, 0.0), (1024.0, 640.0), 1.0, WHITE);
    sheet.round_box((13.0, 13.0), (1011.0, 627.0), 46.0, GREEN);
    let fit = |text: &str, size: f32| size.min(900.0 / text_width(text));
    sheet.text(name, 512.0, 58.0, fit(name, 170.0), WHITE);
    let builders: Vec<&str> = by.split(',').map(str::trim).collect();
    let mut size = (250.0 / builders.len() as f32 * 0.70).min(70.0);
    for builder in &builders {
        size = fit(builder, size);
    }
    sheet.text("BUILT BY", 512.0, 270.0, 40.0, WHITE);
    let step = size / 0.70;
    let top = 335.0 + (270.0 - step * builders.len() as f32) / 2.0;
    for (i, builder) in builders.iter().enumerate() {
        sheet.text(builder, 512.0, top + i as f32 * step, size, WHITE);
    }

    for (face, way) in [(BEND_LEFT, -1.0), (BEND_RIGHT, 1.0)] {
        let (x, y) = (face.0.0 + 150.0, face.0.1 + 150.0);
        sheet.round_box(face.0, face.1, 1.0, BLACK);
        sheet.round_box((x - 146.0, y - 146.0), (x + 146.0, y + 146.0), 20.0, YELLOW);
        for (inset, colour) in [(134.0, BLACK), (127.0, YELLOW)] {
            sheet.round_box((x - inset, y - inset), (x + inset, y + inset), 14.0, colour);
        }
        // The face hangs on its corner, so "up" on the sign is a diagonal here.
        let turned = |px: f32, py: f32| {
            let px = px * way;
            let r = std::f32::consts::FRAC_1_SQRT_2;
            (x + (px + py) * r, y + (py - px) * r)
        };
        let shaft: Vec<Point> = [(-30.0, 105.0), (-30.0, 25.0), (-22.0, -8.0), (12.0, -44.0)]
            .map(|p| turned(p.0, p.1))
            .to_vec();
        sheet.line(&shaft, 30.0, BLACK);
        let mut head = [(62.0, -94.0), (38.0, -14.0), (-20.0, -72.0)].map(|p| turned(p.0, p.1));
        if way < 0.0 {
            head.reverse();
        }
        sheet.fill(&head, BLACK);
    }

    for (face, way) in [(CHEVRON_LEFT, -1.0), (CHEVRON_RIGHT, 1.0)] {
        sheet.round_box(face.0, face.1, 1.0, YELLOW);
        let (x, y) = ((face.0.0 + face.1.0) / 2.0, (face.0.1 + face.1.1) / 2.0);
        for side in [-1.0, 1.0] {
            // From the arrow's point back to one edge.
            let mut half = [
                (68.0, 0.0),
                (2.0, 100.0 * side),
                (-66.0, 100.0 * side),
                (0.0, 0.0),
            ]
            .map(|(px, py): Point| (x + px * way, y + py));
            if side * way < 0.0 {
                half.reverse();
            }
            sheet.fill(&half, BLACK);
        }
    }
    sheet
}

/// A W-shaped steel beam along a line, on posts, its ends turned down into the ground.
fn build_rail(parts: &mut Parts, line: &[Vec3], outward: f32) {
    // The beam's section: (away from the road, up).
    const SECTION: [(f32, f32); 9] = [
        (0.085, 0.42),
        (0.05, 0.445),
        (0.0, 0.475),
        (0.0, 0.525),
        (0.08, 0.575),
        (0.0, 0.625),
        (0.0, 0.675),
        (0.05, 0.705),
        (0.085, 0.73),
    ];
    if line.len() < 2 {
        return;
    }
    let first = parts.positions.len() as u32;
    let count = line.len();
    let way = |i: usize| (line[(i + 1).min(count - 1)] - line[i.max(1) - 1]).normalize();
    for (i, &at) in line.iter().enumerate() {
        let along = way(i);
        let away = Vec3::new(-along.z, 0.0, along.x).normalize() * outward;
        let to_end = i.min(count - 1 - i) as f32;
        let sunk = 0.75 * (1.0 - (to_end / 5.0).min(1.0)).powi(2);
        for (k, &(out, up)) in SECTION.iter().enumerate() {
            let before = SECTION[k.max(1) - 1];
            let after = SECTION[(k + 1).min(SECTION.len() - 1)];
            let (wider, higher) = (after.0 - before.0, after.1 - before.1);
            let normal = (Vec3::Y * wider - away * higher).normalize();
            parts
                .positions
                .push((at + away * out + Vec3::Y * (up - sunk)).into());
            parts.normals.push(normal.into());
            parts.uvs.push([0.0; 2]);
            parts.colours.push([STEEL[0], STEEL[1], STEEL[2], 1.0]);
        }
    }
    let n = SECTION.len() as u32;
    for i in 0..count as u32 - 1 {
        for k in 0..n - 1 {
            let (a, b) = (first + i * n + k, first + (i + 1) * n + k);
            let quad = if outward > 0.0 {
                [a, a + 1, b, b, a + 1, b + 1]
            } else {
                [a, b, a + 1, b, b + 1, a + 1]
            };
            parts.indices.extend(quad);
        }
    }
    for i in (4..count - 4).step_by(3) {
        let along = way(i);
        let away = Vec3::new(-along.z, 0.0, along.x) * outward;
        let place = Transform::from_translation(line[i] + away * 0.17)
            .looking_to(along.with_y(0.0), Vec3::Y);
        parts.block(
            place,
            Vec3::new(-0.07, -0.5, -0.09),
            Vec3::new(0.07, 0.76, 0.09),
            WOOD,
        );
    }
}

fn build(mile: &Placed) -> (Mesh, Mesh) {
    let (mut solid, mut faces) = (Parts::default(), Parts::default());
    for line in mile.rail_lines() {
        let middle = mile.origin + line[line.len() / 2];
        // `rail_lines` run along the road: which side of it are they on?
        let lateral = mile.lateral(middle.x, middle.z);
        build_rail(&mut solid, &line, lateral.signum());
    }
    for prop in mile.props() {
        let place =
            Transform::from_translation(prop.pos).with_rotation(Quat::from_rotation_y(prop.yaw));
        match prop.kind {
            Kind::MileSign => {
                for x in [-0.95, 0.95] {
                    let (from, to) = (
                        Vec3::new(x - 0.06, -0.6, -0.12),
                        Vec3::new(x + 0.06, 2.75, 0.0),
                    );
                    solid.block(place, from, to, WOOD);
                }
                let place = place * Transform::from_xyz(0.0, 1.92, 0.0);
                solid.block(
                    place,
                    Vec3::new(-1.36, -0.85, 0.0),
                    Vec3::new(1.36, 0.85, 0.02),
                    STEEL,
                );
                faces.face(place, Vec2::new(1.36, 0.85), 0.024, MILE_FACE);
            }
            Kind::BendLeft | Kind::BendRight => {
                solid.block(
                    place,
                    Vec3::new(-0.03, -0.5, -0.05),
                    Vec3::new(0.03, 2.6, 0.0),
                    STEEL,
                );
                let on_sheet = if prop.kind == Kind::BendLeft {
                    BEND_LEFT
                } else {
                    BEND_RIGHT
                };
                let place = place
                    * Transform::from_xyz(0.0, 2.05, 0.0)
                        .with_rotation(Quat::from_rotation_z(-45f32.to_radians()));
                solid.block(
                    place,
                    Vec3::new(-0.38, -0.38, 0.0),
                    Vec3::new(0.38, 0.38, 0.01),
                    STEEL,
                );
                faces.face(place, Vec2::splat(0.38), 0.014, on_sheet);
            }
            Kind::ChevronLeft | Kind::ChevronRight => {
                solid.block(
                    place,
                    Vec3::new(-0.03, -0.5, -0.05),
                    Vec3::new(0.03, 1.8, 0.0),
                    STEEL,
                );
                let left = prop.kind == Kind::ChevronLeft;
                let on_sheet = if left { CHEVRON_LEFT } else { CHEVRON_RIGHT };
                let place = place * Transform::from_xyz(0.0, 1.45, 0.0);
                solid.block(
                    place,
                    Vec3::new(-0.3, -0.375, 0.0),
                    Vec3::new(0.3, 0.375, 0.01),
                    STEEL,
                );
                faces.face(place, Vec2::new(0.3, 0.375), 0.014, on_sheet);
            }
            Kind::Post => {
                solid.block(
                    place,
                    Vec3::new(-0.045, -0.3, -0.02),
                    Vec3::new(0.045, 1.0, 0.02),
                    WHITE,
                );
                let amber = [0.9, 0.42, 0.05];
                solid.block(
                    place,
                    Vec3::new(-0.032, 0.82, 0.0),
                    Vec3::new(0.032, 0.95, 0.026),
                    amber,
                );
            }
            Kind::Bench => {
                // It looks out over the edge, away from the road.
                let side =
                    if mile.lateral(prop.pos.x + mile.origin.x, prop.pos.z + mile.origin.z) < 0.0 {
                        1.0
                    } else {
                        -1.0
                    };
                let place = place
                    * Transform::from_rotation(Quat::from_rotation_y(side * -90f32.to_radians()));
                for x in [-0.62, 0.62] {
                    solid.block(
                        place,
                        Vec3::new(x - 0.05, -0.3, -0.2),
                        Vec3::new(x + 0.05, 0.42, 0.2),
                        STEEL,
                    );
                    solid.block(
                        place,
                        Vec3::new(x - 0.04, 0.42, -0.26),
                        Vec3::new(x + 0.04, 0.86, -0.2),
                        STEEL,
                    );
                }
                for z in [-0.19, -0.06, 0.07] {
                    solid.block(
                        place,
                        Vec3::new(-0.85, 0.42, z),
                        Vec3::new(0.85, 0.465, z + 0.11),
                        WOOD,
                    );
                }
                for y in [0.55, 0.71] {
                    solid.block(
                        place,
                        Vec3::new(-0.85, y, -0.2),
                        Vec3::new(0.85, y + 0.12, -0.16),
                        WOOD,
                    );
                }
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
