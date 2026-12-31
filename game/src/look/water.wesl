import bevy_pbr::render::{forward_io::VertexOutput, mesh_view_bindings::{view, globals}};
import long_detour::look::light::{SUN, left, cloud, lightning, windows, night, sun_light, exposed, horizon, hazed, hash};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var photo: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var photo_sampler: sampler;

fn slope(p: vec2<f32>) -> vec2<f32> {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let du = 6.0 * f * (1.0 - f);
    let a = hash(i);
    let b = hash(i + vec2<f32>(1.0, 0.0));
    let c = hash(i + vec2<f32>(0.0, 1.0));
    let d = hash(i + vec2<f32>(1.0, 1.0));
    return du * (vec2<f32>(b - a, c - a) + (a - b - c + d) * u.yx);
}

fn sky(d: vec3<f32>) -> vec3<f32> {
    let t = 1.0 - pow(max(asin(d.y), 0.0) / 1.5707963, 1.0 / 1.4);
    let v = min(textureSampleLevel(photo, photo_sampler, vec2<f32>(atan2(d.x, -d.z) / 6.2831853 + 0.5, clamp(t, 0.001, 0.999)), 0.0).rgb, vec3<f32>(0.93));
    let fair = v / (1.0 - v) * left() * (1.0 - cloud()) + horizon(vec3<f32>(-d.x, d.y, -d.z)) * cloud();
    return mix(fair, horizon(d), exp(-d.y * 9.0) * 0.6);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let p = in.world_position.xz;
    let t = globals.time;
    let to_eye = view.world_position - in.world_position.xyz;
    let dist = length(to_eye);
    let V = to_eye / dist;
    // Gusts darken some of it; the rest lies nearly still.
    let gust = 0.35 + 0.65 * smoothstep(-0.4, 0.8, sin(p.x * 0.013 + p.y * 0.007 + t * 0.05) + sin(p.y * 0.021 - p.x * 0.009));
    let w = slope(p * 0.35 + vec2<f32>(t * 0.25, t * 0.16)) * 0.05
        + slope(vec2<f32>(p.x * 0.8 - p.y * 0.6, p.x * 0.6 + p.y * 0.8) * 1.1 - vec2<f32>(t * 0.5, t * 0.3)) * 0.05
        + slope(p * 3.1 + vec2<f32>(t * 0.9, t * -0.7)) * 0.04 / (1.0 + dist * 0.01);
    let n = normalize(vec3<f32>(-w.x * gust, 1.0, -w.y * gust));
    var R = reflect(-V, n);
    R.y = abs(R.y) + 0.004;
    R = normalize(R);
    let F = 0.02 + 0.98 * pow(1.0 - max(dot(n, V), 0.0), 5.0);
    var c = mix(vec3<f32>(0.018, 0.032, 0.036) * left(), sky(R), clamp(F, 0.0, 1.0));
    // The far shore's windows, drawn out towards us by the ripples.
    if (night() > 0.35) {
        let window = windows(atan2(-V.x, V.z) + w.x * 0.05);
        c += mix(vec3<f32>(1.5, 0.72, 0.22), vec3<f32>(1.3, 1.0, 0.62), window.z) * window.x * F * 0.35 * smoothstep(0.10, 0.0, V.y) * (0.5 + 0.5 * step(0.45, hash(floor(p * 0.9))));
    }
    // Glitter: ripples too small to draw tilt the sun into view.
    let H = normalize(V + SUN);
    let spread = 0.0022 + 0.004 * gust;
    let tilt = length(H.xz / H.y - vec2<f32>(-w.x, -w.y) * -0.5 * gust);
    let sparkle = 0.35 + 1.5 * step(0.72, hash(floor(p * 2.2) + floor(t * 7.0)));
    c += sun_light() * exp(-tilt * tilt / spread) * 1.1 * F * mix(sparkle, 1.0, smoothstep(60.0, 260.0, dist));
    return vec4<f32>(exposed(hazed(c, in.world_position.xyz)), 1.0);
}
