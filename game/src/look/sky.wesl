import bevy_pbr::render::{forward_io::VertexOutput, mesh_view_bindings::view};
import long_road::look::light::{SUN, exposed, horizon, noise};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var photo: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var photo_sampler: sampler;

/// Mountains on the horizon, as heights in radians by direction.
fn ridge(az: f32, wide: f32, seed: f32) -> f32 {
    let x = az * wide;
    return noise(vec2<f32>(x, seed)) * 0.55 + noise(vec2<f32>(x * 2.3, seed + 7.0)) * 0.27
        + noise(vec2<f32>(x * 5.1, seed + 13.0)) * 0.12 + noise(vec2<f32>(x * 13.0, seed + 19.0)) * 0.05;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let d = normalize(in.world_position.xyz - view.world_position);
    let elev = asin(clamp(d.y, -1.0, 1.0));
    let az = atan2(d.x, -d.z);
    let t = 1.0 - pow(max(elev, 0.0) / 1.5707963, 1.0 / 1.4);
    let v = textureSampleLevel(photo, photo_sampler, vec2<f32>(az / 6.2831853 + 0.5, clamp(t, 0.001, 0.999)), 0.0).rgb;
    let u = min(v, vec3<f32>(0.985));
    var c = u / (1.0 - u);
    let away = acos(clamp(dot(d, SUN), -1.0, 1.0));
    // The photograph is balanced cool; an evening is warmer near the sun.
    c *= mix(vec3<f32>(0.96, 0.97, 1.02), vec3<f32>(1.25, 0.96, 0.66), exp(-away * 1.5));
    c = mix(c, horizon(d), exp(-max(elev, 0.0) * 17.0) * 0.75);
    c += vec3<f32>(60.0, 34.0, 13.0) * smoothstep(0.0105, 0.0085, away) + vec3<f32>(3.2, 1.7, 0.6) * exp(-away * 24.0);

    let far = horizon(vec3<f32>(d.x, 0.02, d.z));
    let edge = 0.0012;
    let a = 0.012 + 0.085 * ridge(az, 3.1, 3.0);
    c = mix(c, far * 0.80 + vec3<f32>(0.00, 0.005, 0.02), smoothstep(edge, -edge, elev - a));
    let b = 0.004 + 0.062 * ridge(az, 4.7, 31.0);
    c = mix(c, far * 0.64 + vec3<f32>(0.0, 0.006, 0.016), smoothstep(edge, -edge, elev - b));
    c = mix(c, far * 0.9, smoothstep(0.022, -0.012, elev) * 0.75);
    return vec4<f32>(exposed(c), 1.0);
}
