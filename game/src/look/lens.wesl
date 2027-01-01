// Drops on the camera's glass, in the rain and at speed. Each one is a small lens: in it the picture
// stands on its head. The wind takes them outwards, away from where we're going. And what flies in the
// air, drops or dust, close by the camera: at speed it's a thin line that's gone at once.

/// Cells across the picture's height. Each holds one drop at a time.
const CELLS: f32 = 7.0;

fn dice(at: vec3<f32>) -> vec4<f32> {
    var q = fract(at.xyzx * vec4<f32>(0.1031, 0.1030, 0.0973, 0.1099));
    q += dot(q, q.wzxy + 33.33);
    return fract((q.xxyz + q.yzzw) * q.zywx);
}

/// Where in the picture the glass shows at `uv` instead of `uv` itself, and how much light a drop
/// there lets through. `goal`: where we're going. `many`: 0 none, 1 as many as there are.
fn through(uv: vec2<f32>, goal: vec2<f32>, wide: f32, many: f32, now: f32) -> vec3<f32> {
    if (many < 0.01) { return vec3<f32>(uv, 1.0); }
    let shape = vec2<f32>(wide, 1.0);
    let at = uv * shape * CELLS;
    let cell = floor(at);
    let own = dice(vec3<f32>(cell, 7.0));
    let t = now * mix(0.35, 0.8, own.x) + own.y * 9.0;
    let age = fract(t);
    let d = dice(vec3<f32>(cell, floor(t) % 97.0));
    // Fewer in the middle and round the car: there one looks where one drives, and on the dark road
    // behind it a drop would pass for a stone.
    let off = (cell + 0.5) / CELLS - goal * shape;
    let there = many * mix(0.02, 0.6, smoothstep(0.25, 0.8, length(off * vec2<f32>(1.0, select(1.0, 0.4, off.y > 0.0)))));
    if (d.w > there) { return vec3<f32>(uv, 1.0); }
    let out = off / max(length(off), 0.01);
    // It lands, holds on for a moment, and is blown away. Small ones are many, large ones few.
    let goes = smoothstep(0.35, 1.0, age);
    let size = mix(0.07, 0.23, d.z * d.z) * smoothstep(0.0, 0.05, age) * (1.0 - goes);
    let middle = cell + mix(vec2<f32>(0.38), vec2<f32>(0.62), d.xy) + out * 0.13 * goes * many;
    let from_middle = at - middle;
    // Drawn out the way it goes, and narrower at one end, like an egg.
    let along = dot(from_middle, out);
    let across = dot(from_middle, vec2<f32>(-out.y, out.x));
    let p = vec2<f32>(along / (1.0 + 0.9 * goes * many), across * (1.0 + 0.3 * (d.y - 0.3) * clamp(along / max(size, 0.001), -1.0, 1.0)));
    let r = length(p) / max(size, 0.001);
    if (r > 1.0) { return vec3<f32>(uv, 1.0); }
    let inside = 1.0 - smoothstep(0.7, 1.0, r);
    let seen = middle / CELLS / shape - from_middle / max(size, 0.001) * vec2<f32>(0.10, 0.14);
    return vec3<f32>(mix(uv, clamp(seen, vec2<f32>(0.01), vec2<f32>(0.99)), smoothstep(1.0, 0.8, r)), 1.0 - 0.3 * smoothstep(0.55, 1.0, r) * (0.3 + inside));
}

/// Directions around the place we're going to. In each, something comes by every `APART` metres.
const WAYS: f32 = 110.0;
const APART: f32 = 32.0;

/// How much of a line is at `uv`, 0 to 1. `tall`: half the picture's height a metre away.
/// `gone`: metres driven; `long`: metres that go by while the eye looks; `pixels`: the picture's height.
fn lines(uv: vec2<f32>, goal: vec2<f32>, wide: f32, tall: f32, gone: f32, long: f32, pixels: f32) -> f32 {
    if (long < 0.01) { return 0.0; }
    let off = (uv - goal) * vec2<f32>(wide, 1.0);
    let r = length(off);
    if (r < 0.15) { return 0.0; }
    let turn = (atan2(off.y, off.x) / 6.2831853 + 0.5) * WAYS;
    let way = floor(turn);
    let d = dice(vec3<f32>(way, 3.0, 11.0));
    // So far to the side it flies by; below us there's only so much room over the road.
    let down = off.y / r;
    let side = min(mix(0.9, 2.6, d.x), 1.2 / max(down, 0.01));
    // So far ahead of us is what's seen here.
    let ahead = side / (2.0 * tall * r);
    let at = fract((ahead + gone) / APART + d.y) * APART;
    if (at > long) { return 0.0; }
    let ends = smoothstep(0.0, 0.25, at / long) * smoothstep(1.0, 0.6, at / long);
    // As thin as a pixel can be, and a little more close by.
    let across = abs(fract(turn) - mix(0.25, 0.75, d.z)) / WAYS * 6.2831853 * r * pixels;
    let thin = 0.7 + 0.5 * r;
    return ends * (1.0 - smoothstep(thin * 0.5, thin * 1.3, across)) * smoothstep(0.2, 0.5, r) * mix(0.35, 1.0, d.w);
}

/// Hot air bends light: where in the picture to look instead of `uv`. `pipes`: where the air over each
/// exhaust is; `hot`: how far it reaches, in heights of the picture, and how much it bends, in the
/// calm. `wide`: width / height.
fn shimmer(uv: vec2<f32>, pipes: vec4<f32>, hot: vec2<f32>, wide: f32, time: f32) -> vec2<f32> {
    if (hot.y <= 0.0) { return uv; }
    let left = (uv - pipes.xy) * vec2<f32>(wide, 1.0) / hot.x;
    let right = (uv - pipes.zw) * vec2<f32>(wide, 1.0) / hot.x;
    let p = select(right, left, dot(left, left) < dot(right, right));
    // Taller than wide: it rises.
    let near = 1.0 - dot(p, p * vec2<f32>(1.0, 0.45));
    if (near <= 0.0) { return uv; }
    let rise = p.y * 7.0 + time * 11.0;
    let wave = vec2<f32>(
        sin(rise + 1.5 * sin(p.x * 4.0 + time * 1.7)) + 0.6 * sin(rise * 2.1 + p.x * 8.0),
        0.5 * sin(rise * 1.3 + p.x * 5.0 + 1.0),
    );
    return uv + wave * near * near * hot.x * 0.022 * hot.y / vec2<f32>(wide, 1.0);
}
