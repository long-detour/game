// What stands round your car, for what mirrors it: see surroundings.rs.
import long_detour::look::bent::bent;

@group(constants::MATERIAL_BIND_GROUP) @binding(101) var round_it: texture_cube<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var round_it_sampler: sampler;

/// Whether there's a picture of it: not in the low setting, nor in the first few frames.
fn is_seen() -> bool {
    return dot(bent.dirt.zw, bent.dirt.zw) > 0.5;
}

fn look(way: vec3<f32>) -> vec4<f32> { return textureSampleLevel(round_it, round_it_sampler, way, 0.0); }

/// What stands in direction `r`, lit, hazed and exposed, times how much of it there is; and that, 0
/// to 1. The rest is sky. `turns`: how far `r` turns from one pixel to the next. Where metal curves
/// a lot, the picture is squeezed into less than its own pixels, and a single look would flicker.
fn seen(r: vec3<f32>, turns: f32) -> vec4<f32> {
    let ahead = bent.dirt.zw;
    let flat_ = vec2<f32>(dot(r.xz, vec2<f32>(-ahead.y, ahead.x)), dot(r.xz, ahead));
    // Right below is the car's own shade, and there's no picture of that.
    let low = -0.85 * max(abs(flat_.x), abs(flat_.y));
    let way = vec3<f32>(flat_.x, max(r.y, low), flat_.y);
    // At least as wide as half a pixel of the cube, so that those don't show either.
    let wide = clamp(turns * 0.5, 0.008, 0.16);
    let a = normalize(cross(way, select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(1.0, 0.0, 0.0), abs(way.y) > 0.9))) * wide;
    let b = cross(way, a);
    // Five evenly round a small circle of ways.
    let there = 0.2 * (look(way + a) + look(way + a * 0.309 + b * 0.951) + look(way + a * 0.309 - b * 0.951)
        + look(way - a * 0.809 + b * 0.588) + look(way - a * 0.809 - b * 0.588));
    let shade = mix(1.0, 0.25, smoothstep(0.3, 0.9, -r.y));
    return vec4<f32>(there.rgb * shade, there.a);
}
