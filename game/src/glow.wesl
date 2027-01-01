// What only shines, such as sparks and lightning: the colour of its corners times its own.
import bevy_pbr::render::{forward_io::Vertex, view_transformations::position_world_to_clip};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> colour: vec4<f32>;

struct Shine {
    @builtin(position) position: vec4<f32>,
    @location(0) colour: vec4<f32>,
}

@vertex
fn vertex(v: Vertex) -> Shine {
    return Shine(position_world_to_clip(v.position), v.color * colour);
}

@fragment
fn fragment(in: Shine) -> @location(0) vec4<f32> {
    return vec4<f32>(in.colour.rgb * in.colour.a, 0.0);
}
