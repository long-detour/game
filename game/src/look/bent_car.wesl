// Cars, as Bevy draws them, but bent.
import bevy_pbr::render::{
    mesh_functions,
    forward_io::{Vertex, VertexOutput, decompress_vertex},
    view_transformations::position_world_to_clip,
};
import long_detour::look::bent::bend;

@vertex
fn vertex(packed: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let i = packed.instance_index;
    let v = decompress_vertex(packed, i);
    let metal = bend(i, v.position, v.normal, v.color);
    let world = mesh_functions::get_world_from_local(i);
    out.world_position = mesh_functions::mesh_position_local_to_world(world, vec4<f32>(metal.position, 1.0));
    out.world_normal = mesh_functions::mesh_normal_local_to_world(metal.normal, i);
    out.position = position_world_to_clip(out.world_position.xyz);
    out.color = metal.colour;
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = i;
    return out;
}
