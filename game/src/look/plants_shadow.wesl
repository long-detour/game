import bevy_pbr::prepass::io::VertexOutput;
import long_detour::look::crown::{Form, faraway, model_gone, sieve};
import long_detour::look::light::weather;
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var photo: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var photo_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var<uniform> form: Form;
@fragment
fn fragment(in: VertexOutput) {
    // Its shadow comes and goes with it.
    if (sieve(in.position.xy) < model_gone(faraway(distance(weather.eye.xyz, in.world_position.xyz), form.far.y))) { discard; }
    if (in.uv.x > -0.5 && textureSampleLevel(photo, photo_sampler, in.uv, 1.0).a < 0.4) { discard; }
}
