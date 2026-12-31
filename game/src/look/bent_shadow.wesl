// The shadow of a bent car.
import bevy_pbr::{
    prepass::io::{Vertex, VertexOutput, decompress_vertex},
    render::{mesh_functions, view_transformations::position_world_to_clip},
};
import long_detour::look::bent::bend;

@vertex
fn vertex(packed: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let i = packed.instance_index;
    let v = decompress_vertex(packed, i);
@if(NORMAL_PREPASS_OR_DEFERRED_PREPASS)
    let normal = v.normal;
@else
    let normal = vec3<f32>(0.0, 1.0, 0.0);
    let metal = bend(i, v.position, normal, vec4<f32>(1.0));
    let world = mesh_functions::get_world_from_local(i);
    out.world_position = mesh_functions::mesh_position_local_to_world(world, vec4<f32>(metal.position, 1.0));
    out.position = position_world_to_clip(out.world_position.xyz);
@if(UNCLIPPED_DEPTH_ORTHO_EMULATION) {
    out.unclipped_depth = out.position.z;
    out.position.z = min(out.position.z, 1.0);
}
@if(NORMAL_PREPASS_OR_DEFERRED_PREPASS)
    out.world_normal = mesh_functions::mesh_normal_local_to_world(metal.normal, i);
@if(VERTEX_COLORS)
    out.color = v.color;
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = i;
    return out;
}
