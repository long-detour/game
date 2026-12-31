//! Bent cars, drawn. The physics of a crash moves a coarse grid of points in a car; the graphics
//! card takes the fine metal along (`bent.wesl`), and its shadow. Every car's material can do that
//! from the start, so nothing has to be compiled in the moment of a crash. A car nobody has hit
//! skips it, and one that isn't bending just now sends nothing.

use bevy::{
    asset::embedded_asset,
    ecs::system::SystemParamItem,
    mesh::MeshTag,
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::{
        render_resource::{
            AsBindGroup, AsBindGroupError, BindGroupBuilder, BindGroupLayout, BindGroupLayoutEntry,
            BindingType, Buffer, BufferBindingType, BufferDescriptor, BufferUsages, ShaderStages,
            UnpreparedBindingResource,
        },
        renderer::{RenderDevice, RenderQueue},
    },
    shader::{ShaderRef, load_shader_library},
};

/// Points across, up and along: x fastest, then y, then z.
pub const GRID: [usize; 3] = [5, 3, 9];
pub const POINTS: usize = GRID[0] * GRID[1] * GRID[2];
/// You and the others.
pub const CARS: usize = 1 + ::traffic::COUNT;
/// The grid's corners in the car's frame: just outside the body.
pub const LOW: Vec3 = Vec3::new(-0.90, 0.12, -2.14);
pub const HIGH: Vec3 = Vec3::new(0.90, 1.42, 2.24);

const VEC4: usize = 16;
const BINDING: u32 = 100;

/// What cars are painted and made of.
pub type CarMaterial = ExtendedMaterial<StandardMaterial, Bends>;

/// One buffer for all cars, shared by all their materials.
#[derive(Resource, Asset, TypePath, Clone)]
pub struct Bends(Buffer);

pub struct BendPlugin;

impl Plugin for BendPlugin {
    fn build(&self, app: &mut App) {
        load_shader_library!(app, "bent.wesl");
        embedded_asset!(app, "bent_car.wesl");
        embedded_asset!(app, "bent_shadow.wesl");
        app.add_plugins(MaterialPlugin::<CarMaterial>::default())
            .add_systems(PreStartup, prepare);
    }
}

fn prepare(mut commands: Commands, device: Res<RenderDevice>, queue: Res<RenderQueue>) {
    let buffer = device.create_buffer(&BufferDescriptor {
        label: Some("bent cars"),
        size: ((2 + CARS * POINTS) * VEC4) as u64,
        usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    // In the spare numbers: how high the bumpers sit.
    let [front, rear] = crate::car_body::BUMPERS.map(|at| at.y);
    queue.write_buffer(&buffer, 0, &bytes(&[LOW.extend(front), HIGH.extend(rear)]));
    commands.insert_resource(Bends(buffer));
}

fn bytes(numbers: &[Vec4]) -> Vec<u8> {
    let each = numbers.iter().flat_map(|v| v.to_array());
    each.flat_map(f32::to_le_bytes).collect()
}

impl Bends {
    pub fn on(&self, base: StandardMaterial) -> CarMaterial {
        ExtendedMaterial {
            base,
            extension: self.clone(),
        }
    }

    /// Sends how far each point of car `slot` (0 is you) has moved. Only when that has changed.
    pub fn send(&self, queue: &RenderQueue, slot: usize, moved: &[Vec3; POINTS]) {
        let from = (2 + slot * POINTS) * VEC4;
        queue.write_buffer(&self.0, from as u64, &bytes(&with_strain(moved)));
    }
}

/// What says to a mesh that it's a part of the bent car `slot`; `bumper` 0 is the front one.
pub fn tag(slot: usize, bumper: Option<usize>) -> MeshTag {
    let part = bumper.map_or(0, |end| end as u32 + 1);
    MeshTag::new((slot as u32 + 1) | (part << 8))
}

/// Metres between the points.
fn cell() -> Vec3 {
    (HIGH - LOW) / Vec3::from(GRID.map(|n| (n - 1) as f32))
}

/// Where each point is on a whole car.
pub fn at(i: usize) -> Vec3 {
    let [x, y, _] = GRID;
    LOW + cell() * Vec3::new((i % x) as f32, (i / x % y) as f32, (i / (x * y)) as f32)
}

/// Adds how much the metal round each point is squeezed or torn: 0 not at all, 1 a third or more.
fn with_strain(moved: &[Vec3; POINTS]) -> [Vec4; POINTS] {
    let steps = [1, GRID[0], GRID[0] * GRID[1]];
    let size = cell().to_array();
    std::array::from_fn(|i| {
        let place = [i % GRID[0], i / GRID[0] % GRID[1], i / steps[2]];
        let mut most = 0.0f32;
        for axis in 0..3 {
            let mut look = |k: usize| most = most.max(moved[i].distance(moved[k]) / size[axis]);
            if place[axis] > 0 {
                look(i - steps[axis]);
            }
            if place[axis] + 1 < GRID[axis] {
                look(i + steps[axis]);
            }
        }
        moved[i].extend(((most - 0.02) * 3.0).clamp(0.0, 1.0))
    })
}

impl MaterialExtension for Bends {
    fn vertex_shader() -> ShaderRef {
        "embedded://long_road/look/bent_car.wesl".into()
    }
    fn prepass_vertex_shader() -> ShaderRef {
        "embedded://long_road/look/bent_shadow.wesl".into()
    }
}

impl AsBindGroup for Bends {
    type Data = ();
    type Param = ();

    fn label() -> &'static str {
        "bent cars"
    }

    fn bind_group_data(&self) {}

    fn build_bind_group(
        &self,
        _: &BindGroupLayout,
        _: &RenderDevice,
        _: &mut SystemParamItem<'_, '_, ()>,
        _: bool,
        output: &mut BindGroupBuilder,
    ) -> Result<(), AsBindGroupError> {
        let whole = UnpreparedBindingResource::Buffer(self.0.clone());
        output.binding_resources.push((BINDING, whole));
        Ok(())
    }

    fn bind_group_layout_entries(_: &RenderDevice, _: bool) -> Vec<BindGroupLayoutEntry> {
        vec![BindGroupLayoutEntry {
            binding: BINDING,
            visibility: ShaderStages::VERTEX,
            ty: BindingType::Buffer {
                ty: BufferBindingType::Storage { read_only: true },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        }]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_grid_holds_the_whole_car() {
        assert!((at(0) - LOW).length() < 1e-5);
        assert!((at(POINTS - 1) - HIGH).length() < 1e-5);
        // x fastest, then y, then z.
        assert!(at(1).x > at(0).x && at(GRID[0]).y > at(0).y);
        assert!(at(GRID[0] * GRID[1]).z > at(0).z);
    }

    #[test]
    fn only_what_is_squeezed_is_strained() {
        // A car that is moved as a whole isn't bent.
        let all = with_strain(&[Vec3::X; POINTS]);
        assert!(all.iter().all(|p| p.w == 0.0));
        // Its nose pushed in: strained there, not at the tail.
        let mut moved = [Vec3::ZERO; POINTS];
        moved[..15].fill(Vec3::Z * 0.4);
        let all = with_strain(&moved);
        assert!(all[..30].iter().all(|p| p.w > 0.9));
        assert!(all[30..].iter().all(|p| p.w == 0.0));
    }
}
