import bevy_pbr::prepass::io::VertexOutput;
import long_detour::look::crown::{Form, faraway, model_gone, sieve};
import long_detour::look::light::weather;
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var photo: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var photo_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var<uniform> form: Form;
@fragment
fn fragment(in: VertexOutput) {
    // Its shadow comes and goes with it: the leaves shrink away, as dots would lie on the road as a net.
    let gone = model_gone(faraway(distance(weather.eye.xyz, in.world_position.xyz), form.far.y));
    if (in.uv.x > -0.5) {
        // The third largest copy: a shadow map shows no finer ones, and they take the card twice as long.
        // From 0.41 on as much of it is leaf as of the second from 0.4 on.
        if (textureSampleLevel(photo, photo_sampler, in.uv, 2.0).a < mix(0.41, 1.01, gone)) { discard; }
    } else if (sieve(in.position.xy) < gone) { discard; }
}
