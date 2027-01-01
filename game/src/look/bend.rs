//! Bent cars, drawn. The physics of a crash moves a coarse grid of points in a car; the graphics
//! card takes the fine metal along (`bent.wesl`), and its shadow. Every car's material can do that
//! from the start, so nothing has to be compiled in the moment of a crash. A car nobody has hit
//! skips it, and one that isn't bending just now sends nothing.

use crate::dents::MOST_FALLEN;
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
use wreck::{ACROSS, ALONG, POINTS, UP, Wreck};

/// Points across, up and along: x fastest, then y, then z.
const GRID: [usize; 3] = [ACROSS, UP, ALONG];
/// You and the others.
const CARS: usize = 1 + ::traffic::COUNT;
/// And bumpers that lie on the road.
const SLOTS: usize = CARS + MOST_FALLEN;

const VEC4: usize = 16;
/// What comes before the points: the two corners of the grid, what the windows need to know, and how
/// dirty your car is.
const HEAD: usize = 4;
const BINDING: u32 = 100;

/// What cars are painted and made of.
pub type CarMaterial = ExtendedMaterial<StandardMaterial, Bends>;

/// One buffer for all cars, shared by all their materials.
#[derive(Resource, Asset, TypePath, Clone)]
pub struct Bends(Buffer);

pub struct BendPlugin;

impl Plugin for BendPlugin {
    fn build(&self, app: &mut App) {
        load_shader_library!(app, "around.wesl");
        load_shader_library!(app, "beads.wesl");
        load_shader_library!(app, "bent.wesl");
        load_shader_library!(app, "stuff.wesl");
        embedded_asset!(app, "bent_car.wesl");
        embedded_asset!(app, "bent_shadow.wesl");
        app.add_plugins(MaterialPlugin::<CarMaterial>::default())
            .add_systems(PreStartup, prepare);
    }
}

fn prepare(mut commands: Commands, device: Res<RenderDevice>, queue: Res<RenderQueue>) {
    let buffer = device.create_buffer(&BufferDescriptor {
        label: Some("bent cars"),
        size: ((HEAD + SLOTS * POINTS) * VEC4) as u64,
        usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    // In the spare numbers: how high the bumpers sit.
    let [front, rear] = crate::car_body::BUMPERS.map(|at| at.y);
    queue.write_buffer(
        &buffer,
        0,
        &bytes(&[
            Wreck::LOW.extend(front),
            Wreck::HIGH.extend(rear),
            Vec4::ZERO,
            Vec4::ZERO,
        ]),
    );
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

    /// The slot of a bumper on the road.
    pub fn fallen(which: usize) -> usize {
        CARS + which
    }

    /// Tells the windows of the rain and the wipers: see glass.rs.
    pub fn wet(&self, queue: &RenderQueue, glass: Vec4) {
        queue.write_buffer(&self.0, (2 * VEC4) as u64, &bytes(&[glass]));
    }

    /// Tells the paint of your car how much dust and mud is on it: see dirt.rs.
    pub fn soil(&self, queue: &RenderQueue, [dust, mud]: [f32; 2]) {
        let dirt = Vec4::new(dust, mud, 0.0, 0.0);
        queue.write_buffer(&self.0, (3 * VEC4) as u64, &bytes(&[dirt]));
    }

    /// Sends how far each point of car `slot` (0 is you) has moved. Only when that has changed.
    pub fn send(&self, queue: &RenderQueue, slot: usize, moved: &[Vec3; POINTS]) {
        let from = (HEAD + slot * POINTS) * VEC4;
        queue.write_buffer(&self.0, from as u64, &bytes(&with_strain(moved)));
    }
}

/// Parts of a car that don't just bend with the rest.
#[derive(Clone, Copy)]
pub enum Part {
    Body,
    FrontBumper,
    RearBumper,
    /// Gone once the metal round it has moved far enough: see `lost` in `bent.wesl`.
    Lamp,
}

/// What says to a mesh that it's this part of car `slot`, and whether that's bent.
pub fn tag(slot: usize, part: Part, bent: bool) -> MeshTag {
    let whole = u32::from(!bent) << 16;
    MeshTag::new((slot as u32 + 1) | ((part as u32) << 8) | whole)
}

/// Metres between the points.
fn cell() -> Vec3 {
    (Wreck::HIGH - Wreck::LOW) / Vec3::from(GRID.map(|n| (n - 1) as f32))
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
        "embedded://long_detour/look/bent_car.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://long_detour/look/bent_car.wesl".into()
    }
    fn prepass_vertex_shader() -> ShaderRef {
        "embedded://long_detour/look/bent_shadow.wesl".into()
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
            visibility: ShaderStages::VERTEX_FRAGMENT,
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
