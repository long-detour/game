// What stands round your car, for what mirrors it: see surroundings.rs.
import long_detour::look::bent::bent;

@group(constants::MATERIAL_BIND_GROUP) @binding(101) var round_it: texture_cube<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var round_it_sampler: sampler;

/// Whether there's a picture of it: not in the low setting, nor in the first few frames.
fn is_seen() -> bool {
    return dot(bent.dirt.zw, bent.dirt.zw) > 0.5;
}

/// The road in one's own headlamps is so bright that it would run along every edge as a row of dots.
const LIT_ROAD: f32 = 0.25;

fn look(way: vec3<f32>) -> vec4<f32> {
    let there = textureSampleLevel(round_it, round_it_sampler, way, 0.0);
    let most = max(there.r, max(there.g, there.b));
    let allowed = mix(LIT_ROAD, 1000.0, smoothstep(-0.12, 0.0, way.y / max(length(way), 0.001)));
    return vec4<f32>(there.rgb * min(1.0, allowed / max(most, 0.001)), there.a);
}

/// The direction to look in for `r`, from the car. Right below is the car's own shade, and there's no
/// picture of that.
fn from_car(r: vec3<f32>) -> vec3<f32> {
    let ahead = bent.dirt.zw;
    let flat_ = vec2<f32>(dot(r.xz, vec2<f32>(-ahead.y, ahead.x)), dot(r.xz, ahead));
    return vec3<f32>(flat_.x, max(r.y, -0.85 * max(abs(flat_.x), abs(flat_.y))), flat_.y);
}

/// What stands in direction `r`, lit, hazed and exposed, times how much of it there is; and that, 0
/// to 1. The rest is sky. `over`: how `r` turns from one pixel to the next, where it does so most.
/// Where metal curves a lot, all of that arc falls into one pixel, and a few looks would flicker.
fn seen(r: vec3<f32>, over: vec3<f32>) -> vec4<f32> {
    let way = from_car(r);
    let arc = length(over);
    // Half a pixel of the cube to all sides, so that those don't show.
    let a = normalize(cross(way, select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(1.0, 0.0, 0.0), abs(way.y) > 0.9))) * 0.008;
    let b = cross(way, a);
    var there = vec4<f32>(0.0);
    if (arc < 0.03) {
        // Five evenly round a small circle of ways.
        there = 0.2 * (look(way + a) + look(way + a * 0.309 + b * 0.951) + look(way + a * 0.309 - b * 0.951)
            + look(way - a * 0.809 + b * 0.588) + look(way - a * 0.809 - b * 0.588));
    } else {
        // All along the arc, a little to one side and the other. More than a fifth of a turn is too much for it.
        let looks = clamp(ceil(arc / 0.02), 5.0, 16.0);
        let step_ = over * min(1.0, 1.2 / arc) / looks;
        // With a fixed end: where a surface has no normal `looks` isn't a number, and it would go on for ever.
        for (var k = 0; k < 16; k++) {
            let i = f32(k);
            if (i >= looks) { break; }
            let side = select(-1.0, 1.0, fract(i * 0.5) > 0.25);
            there += look(from_car(r + step_ * (i + 0.5 - looks * 0.5)) + a * side);
        }
        there /= looks;
    }
    let shade = mix(1.0, 0.25, smoothstep(0.3, 0.9, -r.y));
    return vec4<f32>(there.rgb * shade, there.a);
}
