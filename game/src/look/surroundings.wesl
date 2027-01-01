// What stands round your car, for what mirrors it: see surroundings.rs.
import long_detour::look::bent::bent;

@group(constants::MATERIAL_BIND_GROUP) @binding(101) var round_it: texture_cube<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var round_it_sampler: sampler;

/// Whether there's a picture of it: not in the low setting, nor in the first few frames.
fn is_seen() -> bool {
    return dot(bent.dirt.zw, bent.dirt.zw) > 0.5;
}

/// What stands in direction `r`, lit, hazed and exposed, times how much of it there is; and that, 0
/// to 1. The rest is sky.
fn seen(r: vec3<f32>) -> vec4<f32> {
    let ahead = bent.dirt.zw;
    let flat_ = vec2<f32>(dot(r.xz, vec2<f32>(-ahead.y, ahead.x)), dot(r.xz, ahead));
    // Right below is the car's own shade, and there's no picture of that.
    let low = -0.85 * max(abs(flat_.x), abs(flat_.y));
    let there = textureSampleLevel(round_it, round_it_sampler, vec3<f32>(flat_.x, max(r.y, low), flat_.y), 0.0);
    let shade = mix(1.0, 0.25, smoothstep(0.3, 0.9, -r.y));
    return vec4<f32>(there.rgb * shade, there.a);
}
