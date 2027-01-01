import bevy_pbr::prepass::io::VertexOutput;
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var photo: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var photo_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var<uniform> form: vec4<f32>;
@fragment
fn fragment(in: VertexOutput) {
    // The third largest copy, as in `plants_shadow.wesl`.
    if (form.x > 0.0 && textureSampleLevel(photo, photo_sampler, in.uv, 0, 2.0).a < 0.42) { discard; }
}
