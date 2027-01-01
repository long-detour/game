// What the parts of a car are made of: paint with metal flakes, rubber, cloth, plastic, leather, carpet, steel,
// and the dark joint round a door or the bonnet, and thin trim.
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
fn seen(size: f32, pixel: f32) -> f32 { return 1.0 - smoothstep(0.25, 0.8, pixel / size); }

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

/// A place on the car laid flat, along whichever way the surface faces most.
struct Flat { p: vec2<f32>, along: vec3<f32>, across: vec3<f32> }

fn flat_on(at: vec3<f32>, n: vec3<f32>) -> Flat {
    let a = abs(n);
    var along = vec3<f32>(1.0, 0.0, 0.0);
    var across = vec3<f32>(0.0, 0.0, 1.0);
    if (a.x > a.y && a.x > a.z) { along = vec3<f32>(0.0, 1.0, 0.0); }
    else if (a.z > a.y) { across = vec3<f32>(0.0, 1.0, 0.0); }
    return Flat(vec2<f32>(dot(at, along), dot(at, across)), along, across);
}

/// Threads over and under each other, seen along whichever way the cloth faces most: which way they
/// turn its surface, and how deep between them we are, 0 to 1.
fn weave(at: vec3<f32>, n: vec3<f32>, pixel: f32) -> vec4<f32> {
    const THREAD: f32 = 0.0024;
    let left = seen(THREAD, pixel);
    if (left <= 0.0) { return vec4<f32>(0.0, 0.0, 0.0, 0.25); }
    let on = flat_on(at, n);
    let p = on.p / THREAD;
    let over = fract((floor(p.x) + floor(p.y)) * 0.5) < 0.25;
    let f = fract(p) * 2.0 - 1.0;
    // The thread on top is round across its own run.
    let turn = select(on.along * f.x, on.across * f.y, over);
    let deep = select(f.x * f.x, f.y * f.y, over);
    return vec4<f32>(turn * 0.4 * left, mix(0.25, deep * 0.75, left));
}

/// The fine leather-like grain of moulded plastic.
fn grain(at: vec3<f32>, pixel: f32) -> vec3<f32> {
    const SIZE: f32 = 0.0016;
    let left = seen(SIZE, pixel);
    if (left <= 0.0) { return vec3<f32>(0.0); }
    return (dice3(floor(at / SIZE)) - 0.5) * 0.10 * left;
}

/// Spots scattered about evenly, one to each square of `p`.
struct Spot {
    /// From the middle of the nearest one.
    to: vec2<f32>,
    /// How far that is, and how far the next one.
    near: f32,
    next: f32,
    /// Another for each, 0 to 1.
    dice: f32,
}

fn spot(p: vec2<f32>) -> Spot {
    var out = Spot(vec2<f32>(0.0), 9.0, 9.0, 0.0);
    for (var i = 0; i < 9; i++) {
        let cell = floor(p) + vec2<f32>(f32(i % 3), f32(i / 3)) - 1.0;
        let dice = dice3(vec3<f32>(cell, 5.0));
        let to = p - cell - 0.15 - 0.7 * dice.xy;
        let d = length(to);
        if (d < out.near) { out = Spot(to, d, out.near, dice.z); }
        else if (d < out.next) { out.next = d; }
    }
    return out;
}

/// Leather: small cushions of many shapes with creases between them. Which way they turn its
/// surface, and how deep in a crease we are, 0 to 1.
fn creases(at: vec3<f32>, n: vec3<f32>, pixel: f32) -> vec4<f32> {
    const SIZE: f32 = 0.0030;
    const EVEN: f32 = 0.3;
    let left = seen(SIZE, pixel);
    if (left <= 0.0) { return vec4<f32>(0.0, 0.0, 0.0, EVEN); }
    let on = flat_on(at, n);
    let s = spot(on.p / SIZE);
    let deep = 1.0 - smoothstep(0.0, 0.35, s.next - s.near);
    return vec4<f32>((on.along * s.to.x + on.across * s.to.y) * 0.22 * left, mix(EVEN, deep, left));
}

/// A carpet's short pile: which way a tuft turns its surface, and how deep between them we are, 0 to 1.
fn pile(at: vec3<f32>, n: vec3<f32>, pixel: f32) -> vec4<f32> {
    const SIZE: f32 = 0.0032;
    let left = seen(SIZE, pixel);
    if (left <= 0.0) { return vec4<f32>(0.0, 0.0, 0.0, 0.5); }
    let on = flat_on(at, n);
    let s = spot(on.p / SIZE);
    let deep = clamp(s.near * s.near * 1.6 + 0.35 * s.dice, 0.0, 1.0);
    return vec4<f32>((on.along * s.to.x + on.across * s.to.y) * 0.6 * left, mix(0.5, deep, left));
}

/// Steel brushed from side to side: the fine scratches turn the light up and down.
fn brushed(at: vec3<f32>, pixel: f32) -> vec3<f32> {
    const SIZE: f32 = 0.0006;
    let left = seen(SIZE, pixel);
    if (left <= 0.0) { return vec3<f32>(0.0); }
    let scratch = dice3(floor(at / vec3<f32>(0.03, SIZE, SIZE)));
    return vec3<f32>(0.0, scratch.yz - 0.5) * 0.12 * left;
}
