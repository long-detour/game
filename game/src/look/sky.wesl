import bevy_pbr::render::{forward_io::VertexOutput, mesh_view_bindings::{view, globals}};
import long_road::look::light::{SUN, exposed, horizon, noise, hash, night, cloud, left, lightning, windows};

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
    let n = night();
    // The photograph has the sun in it: it has to go when the sun does.
    let gone = smoothstep(0.0, 0.14, n);
    let shape = c / (1.0 + c * 1.1);
    // What's left is its clouds, lit from below the horizon: fire low down, blue above.
    let fire = exp(-max(elev, 0.0) * 5.0) * exp(-away * 0.9) * (1.0 - smoothstep(0.35, 0.8, n));
    let dusk = mix(vec3<f32>(0.62, 0.86, 1.30), vec3<f32>(3.4, 1.25, 0.50), clamp(fire * 1.5, 0.0, 1.0));
    c = mix(c, shape * shape * (1.0 - 0.45 * exp(-away * 11.0)) * 1.9 * dusk, gone) * left();
    if (n > 0.45) {
        // Stars, one in some of the squares of a net over the sky; and the moon, above where the sun went.
        let up = max(elev, 0.0);
        let net = vec2<f32>(az * max(cos(elev), 0.05), elev) * 95.0;
        let square = floor(net);
        let spot = vec2<f32>(hash(square), hash(square + 31.0)) * 0.7 + 0.15;
        let size = hash(square + 57.0);
        let wide = max(fwidth(elev) * 95.0, 0.03);
        let star = smoothstep(wide * 1.1, 0.0, length(fract(net) - spot)) * smoothstep(0.84, 1.0, size) * size;
        c += vec3<f32>(0.85, 0.92, 1.0) * star * 0.75 * smoothstep(0.5, 0.95, n) * smoothstep(0.03, 0.30, up);
        let high = normalize(vec3<f32>(SUN.x, 0.205, SUN.z));
        let off = acos(clamp(dot(d, high), -1.0, 1.0));
        let rise = smoothstep(0.6, 0.9, n);
        c += (vec3<f32>(2.6, 2.7, 2.6) * smoothstep(0.0135, 0.0115, off) * (0.72 + 0.28 * noise(d.xy * 210.0))
            + vec3<f32>(0.10, 0.14, 0.22) * exp(-off * 9.0)) * rise;
    }
    c = mix(c, horizon(d), exp(-max(elev, 0.0) * 17.0) * 0.75);
    // The sun goes down behind the hills.
    let sunk = acos(clamp(dot(d, normalize(vec3<f32>(SUN.x, SUN.y - n * 0.42, SUN.z))), -1.0, 1.0));
    c += (vec3<f32>(60.0, 34.0, 13.0) * mix(vec3<f32>(1.0), vec3<f32>(0.5, 0.2, 0.07), smoothstep(0.0, 0.35, n)) * smoothstep(0.0105, 0.0085, sunk)
        + vec3<f32>(3.2, 1.7, 0.6) * exp(-sunk * 24.0) * (1.0 - smoothstep(0.15, 0.45, n)));
    let storm = cloud();
    if (storm > 0.0) {
        // Clouds on a ceiling, seen from below: they crowd together towards the horizon.
        let at = d.xz / (max(d.y, 0.0) + 0.16);
        let drift = vec2<f32>(globals.time * 0.012, globals.time * 0.02);
        let lumps = noise(at * 1.1 + drift) * 0.5 + noise(at * 2.7 + drift * 1.7 + 5.0) * 0.28 + noise(at * 6.3 + drift * 2.3 + 9.0) * 0.15 + noise(at * 14.0 + 3.0) * 0.07;
        let grey = mix(vec3<f32>(0.030, 0.036, 0.048), vec3<f32>(0.175, 0.190, 0.215), smoothstep(0.38, 0.70, lumps)) * left() + lightning() * (0.25 + lumps);
        // It thickens in patches, and lets the last light through at the edge.
        let shut = smoothstep(0.0, 1.0, clamp(storm * 1.9 - 0.9 * lumps, 0.0, 1.0));
        c = mix(c, mix(horizon(d), grey, smoothstep(-0.01, 0.09, elev)), shut);
    }

    let far = horizon(vec3<f32>(d.x, 0.02, d.z));
    let edge = 0.0012;
    let a = 0.012 + 0.085 * ridge(az, 3.1, 3.0);
    c = mix(c, far * 0.80 + vec3<f32>(0.00, 0.005, 0.02), smoothstep(edge, -edge, elev - a));
    let b = 0.004 + 0.062 * ridge(az, 4.7, 31.0);
    c = mix(c, far * 0.64 + vec3<f32>(0.0, 0.006, 0.016), smoothstep(edge, -edge, elev - b));
    c = mix(c, far * 0.9, smoothstep(0.022, -0.012, elev) * 0.75);
    if (n > 0.35 && elev > -0.01 && elev < 0.03) {
        let window = windows(az);
        c += mix(vec3<f32>(1.5, 0.72, 0.22), vec3<f32>(1.3, 1.0, 0.62), window.z) * window.x * smoothstep(0.0013, 0.0006, abs(elev - window.y));
    }
    return vec4<f32>(exposed(c), 1.0);
}
