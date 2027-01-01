// What only shines, such as sparks, lightning and the light of headlamps on the road: the colour of its corners times its own.
import bevy_pbr::render::{
    forward_io::Vertex,
    mesh_functions::{get_world_from_local, mesh_position_local_to_world},
    view_transformations::position_world_to_clip,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> colour: vec4<f32>;

struct Shine {
    @builtin(position) position: vec4<f32>,
    @location(0) colour: vec4<f32>,
}

@vertex
fn vertex(v: Vertex) -> Shine {
    let at = mesh_position_local_to_world(
        get_world_from_local(v.instance_index),
        vec4<f32>(v.position, 1.0),
    );
    return Shine(position_world_to_clip(at.xyz), v.color * colour);
}

@fragment
fn fragment(in: Shine) -> @location(0) vec4<f32> {
    return vec4<f32>(in.colour.rgb * in.colour.a, 0.0);
}
