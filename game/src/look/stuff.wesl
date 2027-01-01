// What the parts of a car are made of: paint with metal flakes, rubber, cloth, plastic.
// Patterns lie on the car itself, in metres, and fade out before they get finer than a pixel.

/// What it is and how open to the light, out of a corner's alpha: see `made_of` in car_body/shape.rs.
struct Stuff { kind: u32, open: f32 }

fn stuff(alpha: f32) -> Stuff {
    let kind = floor((alpha + 0.25) * 0.5);
    return Stuff(u32(max(kind, 0.0)), clamp(alpha - 2.0 * kind, 0.0, 1.0));
}

fn dice3(p: vec3<f32>) -> vec3<f32> {
    var q = fract(p * vec3<f32>(0.1031, 0.1030, 0.0973));
    q += dot(q, q.yxz + 33.33);
    return fract((q.xxy + q.yxx) * q.zyx);
}

/// How much of a pattern with parts of `size` metres is left where a pixel is `pixel` metres wide.
fn seen(size: f32, pixel: f32) -> f32 { return 1.0 - smoothstep(0.35, 1.1, pixel / size); }

/// Thin flakes of metal, each lying a little differently: which way they turn the light at `at`.
fn flakes(at: vec3<f32>, pixel: f32) -> vec3<f32> {
    const SIZE: f32 = 0.0008;
    // From very near they'd be little squares, so they get weaker there too.
    let left = seen(SIZE, pixel) * mix(0.3, 1.0, smoothstep(0.15, 0.5, pixel / SIZE));
    if (left <= 0.0) { return vec3<f32>(0.0); }
    let one = dice3(floor(at / SIZE)) * 2.0 - 1.0;
    // Most lie flat, some few don't.
    return one * dot(one, one) * 0.30 * left;
}

/// Threads over and under each other, seen along whichever way the cloth faces most: which way they
/// turn its surface, and how deep between them we are, 0 to 1.
fn weave(at: vec3<f32>, n: vec3<f32>, pixel: f32) -> vec4<f32> {
    const THREAD: f32 = 0.0024;
    let left = seen(THREAD, pixel);
    if (left <= 0.0) { return vec4<f32>(0.0, 0.0, 0.0, 0.25); }
    let a = abs(n);
    var along = vec3<f32>(1.0, 0.0, 0.0);
    var across = vec3<f32>(0.0, 0.0, 1.0);
    if (a.x > a.y && a.x > a.z) { along = vec3<f32>(0.0, 1.0, 0.0); }
    else if (a.z > a.y) { across = vec3<f32>(0.0, 1.0, 0.0); }
    let p = vec2<f32>(dot(at, along), dot(at, across)) / THREAD;
    let over = fract((floor(p.x) + floor(p.y)) * 0.5) < 0.25;
    let f = fract(p) * 2.0 - 1.0;
    // The thread on top is round across its own run.
    let turn = select(along * f.x, across * f.y, over);
    let deep = select(f.x * f.x, f.y * f.y, over);
    return vec4<f32>(turn * 0.4 * left, mix(0.25, deep * 0.75, left));
}

/// The fine leather-like grain of moulded plastic.
fn grain(at: vec3<f32>, pixel: f32) -> vec3<f32> {
    const SIZE: f32 = 0.0016;
    let left = seen(SIZE, pixel);
    if (left <= 0.0) { return vec3<f32>(0.0); }
    return (dice3(floor(at / SIZE)) - 0.5) * 0.35 * left;
}
