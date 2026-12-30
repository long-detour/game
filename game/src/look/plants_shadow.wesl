import bevy_pbr::prepass::io::VertexOutput;
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var photo: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var photo_sampler: sampler;
@fragment
fn fragment(in: VertexOutput) {
    if (in.uv.x > -0.5 && textureSampleLevel(photo, photo_sampler, in.uv, 1.0).a < 0.4) { discard; }
}
