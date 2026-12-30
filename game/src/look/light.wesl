// The evening's light, for everything we draw ourselves: sun, sky light, haze.
// 1.0 is about the brightness of the sky overhead times two; `exposed` turns it into the picture's units.
import bevy_pbr::render::{mesh_view_bindings::{view, lights}, shadows::fetch_directional_shadow};

const SUN: vec3<f32> = vec3<f32>(-0.56651, 0.15643, -0.80907);
const SUN_LIGHT: vec3<f32> = vec3<f32>(8.6, 4.9, 2.05);
const PI: f32 = 3.14159265;
/// Where the shadow map ends, and the shadows worked out beforehand take over.
const SHADOWS_END: f32 = 78.0;

fn exposed(c: vec3<f32>) -> vec3<f32> { return c * view.exposure * 800.0; }

fn hash(p: vec2<f32>) -> f32 {
    var q = fract(vec3<f32>(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(hash(i), hash(i + vec2<f32>(1.0, 0.0)), u.x),
        mix(hash(i + vec2<f32>(0.0, 1.0)), hash(i + vec2<f32>(1.0, 1.0)), u.x), u.y);
}

/// The hazy air low in direction `d`: brighter and warmer the nearer to the sun.
fn horizon(d: vec3<f32>) -> vec3<f32> {
    let away = acos(clamp(dot(d, SUN), -1.0, 1.0));
    return vec3<f32>(0.300, 0.285, 0.330)
        + vec3<f32>(2.05, 1.32, 0.70) * exp(-away * 2.1)
        + vec3<f32>(6.0, 3.3, 1.1) * exp(-away * 8.0);
}

/// What the sky gives a surface facing `n`, already averaged.
fn sky_light(n: vec3<f32>) -> vec3<f32> {
    let towards = 0.5 + 0.5 * dot(n, normalize(vec3<f32>(SUN.x, 0.0, SUN.z)));
    let side = mix(vec3<f32>(0.27, 0.28, 0.35), vec3<f32>(0.80, 0.64, 0.52), towards);
    let up = vec3<f32>(0.48, 0.52, 0.66);
    let down = vec3<f32>(0.25, 0.19, 0.12);
    let y = n.y * n.y;
    return mix(side, select(down, up, n.y > 0.0), y);
}

/// How much sun gets here, 0 to 1. `far` is the answer worked out beforehand, for beyond the shadow map.
fn sunshine(p: vec4<f32>, n: vec3<f32>, frag: vec2<f32>, far: f32) -> f32 {
    let m = view.view_from_world;
    let z = dot(vec4<f32>(m[0].z, m[1].z, m[2].z, m[3].z), p);
    let t = smoothstep(SHADOWS_END * 0.72, SHADOWS_END * 0.97, -z);
    if (t >= 1.0) { return far; }
    return mix(fetch_directional_shadow(0u, p, n, z, frag), far, t);
}

/// The same with a soft edge, for the ground: four looks, spread the way a low sun stretches shadows.
/// `end` is where the baked shade takes over.
fn soft_sunshine(p: vec4<f32>, n: vec3<f32>, frag: vec2<f32>, far: f32, end: f32) -> f32 {
    let m = view.view_from_world;
    let z = dot(vec4<f32>(m[0].z, m[1].z, m[2].z, m[3].z), p);
    let t = smoothstep(end * 0.72, end * 0.97, -z);
    if (t >= 1.0) { return far; }
    // Further off an edge is finer than a pixel, and one look will do.
    if (-z > 32.0) { return mix(fetch_directional_shadow(0u, p, n, z, frag), far, t); }
    let along = vec3<f32>(-0.5736, 0.0, -0.8191);
    let across = vec3<f32>(0.8191, 0.0, -0.5736);
    var sum = 0.0;
    for (var i = 0; i < 4; i++) {
        let f = f32(i) - 1.5;
        let g = f32((i * 2) % 4 + i / 2) - 1.5;
        sum += fetch_directional_shadow(0u, p + vec4<f32>(along * f * 0.16 + across * g * 0.026, 0.0), n, z, frag);
    }
    return mix(sum * 0.25, far, t);
}

/// The air between us and `p`: its own light, and how much of what's behind it comes through.
fn haze(p: vec3<f32>) -> vec4<f32> {
    let v = p - view.world_position;
    let d = length(v);
    // Thicker low down, over the lake.
    let low = clamp(1.25 - (p.y + view.world_position.y) * 0.5 * 0.006, 0.45, 1.5);
    let clear = exp(-d * 0.00098 * low);
    // Blue is lost first.
    let loss = pow(vec3<f32>(clear), vec3<f32>(0.87, 1.0, 1.22));
    return vec4<f32>(horizon(v / max(d, 0.01)) * 0.86 * (1.0 - loss), clear);
}

fn hazed(c: vec3<f32>, p: vec3<f32>) -> vec3<f32> {
    let air = haze(p);
    return c * air.a + air.rgb;
}
