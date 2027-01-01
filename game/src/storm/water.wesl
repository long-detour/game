// What the rain does on the road: drops that burst on the asphalt, and spray behind the wheels.
// Nothing is kept from frame to frame: where each one is follows from its number and the time.
// position: its own random numbers, 0 to 1. uv: which corner. uv.x beyond 2 is spray.
import bevy_pbr::render::{forward_io::Vertex, mesh_view_bindings::{view, globals}, view_transformations::position_world_to_clip};
import long_detour::look::light::{exposed, sky_light, hazed, hash, night, lamps, weather, SUN, sun_light};

struct Water {
    /// How the car moves, m/s; how much rain, 0 to 1.
    going: vec4<f32>,
    /// How that changes, m/s²; how far along the road the camera is.
    turning: vec4<f32>,
    /// Where each wheel touches the road, and how much it throws up.
    wheels: array<vec4<f32>, 4>,
    /// The road from the camera on, a point every `STEP` metres: its middle, and to its edge.
    middle: array<vec4<f32>, 16>,
    edge: array<vec4<f32>, 16>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<storage, read> water: Water;

const STEP: f32 = 2.0;
const REACH: f32 = 30.0;
/// Seconds that a drop takes to burst, and that spray hangs in the air.
const BURST: f32 = 0.16;
const HANGS: f32 = 0.75;
/// Half the car's body, in metres, how high its middle is over the road, and how far from it the
/// spray begins to fade: what's flat would be cut off by the doors along a hard line.
const BODY: vec3<f32> = vec3<f32>(0.80, 0.36, 2.05);
const MIDDLE: f32 = 0.56;
const FADES: f32 = 0.35;

struct Drop {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    /// 0 to 1 of its life; how strong; 1 for spray.
    @location(1) age: f32,
    @location(2) strength: f32,
    @location(3) spray: f32,
    @location(4) light: vec3<f32>,
    /// Its own number, another each time it bursts.
    @location(5) @interpolate(flat) own: f32,
    /// Where it's drawn, from the middle of the car's body: to its right, up, and ahead.
    @location(6) beside: vec3<f32>,
    /// 1 for the wave at a tyre's side.
    @location(7) @interpolate(flat) wave: f32,
}

struct Placed { wave: f32, at: vec3<f32>, wide: f32, high: f32, age: f32, strength: f32, own: f32 }

/// Each time it comes round it bursts somewhere else, and stays there while it does.
fn burst(seed: vec3<f32>) -> Placed {
    let turn = globals.time / BURST + seed.x * 7.0;
    let age = fract(turn);
    let place = vec2<f32>(hash(vec2<f32>(floor(turn), seed.y * 911.0)), hash(vec2<f32>(seed.z * 733.0, floor(turn))));
    let ahead = fract(place.x - water.turning.w / REACH) * REACH;
    let i = min(u32(ahead / STEP), 14u);
    let t = ahead / STEP - f32(i);
    let at = mix(water.middle[i].xyz, water.middle[i + 1u].xyz, t)
        + mix(water.edge[i].xyz, water.edge[i + 1u].xyz, t) * (place.y * 2.0 - 1.0);
    let size = (0.025 + 0.045 * sqrt(age)) * (0.65 + 0.7 * place.y);
    let falls = step(seed.y, water.going.w);
    return Placed(0.0, at, size, size * 2.0, age, falls * (1.0 - age) * (1.0 - smoothstep(18.0, REACH, ahead)), place.x);
}

/// It left its wheel a moment ago, where the wheel was then, and slows down in the air. Two kinds, as on
/// a real road: the tread throws up fine mist behind it, and the tyre pushes a low wave out to its side.
fn spray(seed: vec3<f32>, wheel: vec4<f32>) -> Placed {
    let wave = step(0.72, fract(seed.z * 7.31));
    let hangs = mix(HANGS, 0.42, wave);
    let turn = globals.time / hangs + seed.x;
    let age = fract(turn);
    let own = vec3<f32>(hash(vec2<f32>(floor(turn), seed.y * 517.0)), hash(vec2<f32>(seed.y * 311.0, floor(turn))), seed.z) - 0.5;
    let t = age * hangs;
    let was = wheel.xyz - water.going.xyz * t + 0.5 * water.turning.xyz * t * t;

    let side = normalize(water.wheels[1].xyz - water.wheels[0].xyz);
    let axle = 0.5 * (water.wheels[2].xyz + water.wheels[3].xyz);
    let hand = sign(dot(wheel.xyz - axle, side));
    let mist = water.going.xyz * 0.25 + own * vec3<f32>(2.4, 1.2, 2.4) + vec3<f32>(0.0, 1.25, 0.0);
    let pushed = water.going.xyz * 0.55 + side * hand * (3.2 + 3.0 * own.x) + vec3<f32>(0.0, 1.5 + 1.6 * own.y, 0.0);
    let drift = mix(mist, pushed, wave) * (1.0 - exp(-1.8 * t)) / 1.8 - vec3<f32>(0.0, 4.9 * wave * t * t, 0.0);
    // Wide from the start: a small young one would be seen as a ball.
    let size = mix(0.30 + 0.50 * sqrt(age) * (0.7 + 0.6 * seed.z), 0.10 + 0.24 * sqrt(age), wave);
    let from_ = was + side * hand * 0.14 * wave + own * mix(0.25, 0.10, wave);
    let at = from_ + drift + vec3<f32>(0.0, 0.05 + size * 0.45, 0.0);

    // Not in the driver's eyes.
    let clear = clamp((distance(at, view.world_position) - 0.8) / 1.2, 0.0, 1.0);
    // Beside the car, or once it has left its back: on that it would lie as a grey patch.
    let along = normalize(water.going.xyz + vec3<f32>(0.001, 0.0, 0.0));
    let left = dot(axle - at, along);
    let beside = smoothstep(0.98, 1.20, abs(dot(at - axle, side)));
    // A front wheel's wave is gone before the door behind that wheel: across the paint it looks like scratches.
    let off_door = max(1.0 - smoothstep(0.35, 0.75, dot(wheel.xyz - at, along)), smoothstep(0.2, 0.8, left));
    // Mist is drawn out forwards too: it starts as much further back, or it would dull the tail's paint.
    let reach = (1.0 - wave) * size * 1.1;
    let fade = (1.0 - age) * min(age * mix(4.0, 10.0, wave), 1.0) * max(smoothstep(0.9, 1.5, left - reach), beside * mix(0.3, 1.0, wave)) * mix(1.0, off_door, wave);
    let strong = mix(0.24, 0.9, wave);
    // On a road that's only damp there are fewer, not fainter: each costs as much to paint.
    let some = step(fract(seed.x * 13.7 + seed.y * 91.0), wheel.w * 1.7);
    return Placed(wave, at, size * mix(1.3, 1.7, wave), size * 1.3, age, some * strong * sqrt(wheel.w) * fade * clear, own.x + 0.5);
}

@vertex
fn vertex(v: Vertex) -> Drop {
    var out: Drop;
    let sprays = v.uv.x > 2.0;
    var corner = v.uv;
    var p: Placed;
    if (sprays) {
        corner.x -= 4.0;
        // Its wheel is in the height of its normal.
        p = spray(v.position, water.wheels[u32(v.normal.y + 0.5)]);
    } else {
        p = burst(v.position);
    }
    var right = view.world_from_view[0].xyz;
    var up = select(vec3<f32>(0.0, 1.0, 0.0), view.world_from_view[1].xyz, sprays);
    if (sprays && p.wave < 0.5) {
        // Mist is drawn out the way the car goes, as far as that's across the view: one trail, not single puffs.
        let pull = water.going.xyz / (length(water.going.xyz) + 4.0);
        let across = vec2<f32>(dot(pull, right), dot(pull, up));
        let long = length(across);
        let way = across / max(long, 0.001);
        let first = right;
        right = (first * way.x + up * way.y) * (1.0 + 1.3 * long);
        up = up * way.x - first * way.y;
    }
    let raised = select(corner.y, corner.y - 0.5, sprays);
    let world = p.at + right * corner.x * p.wide + up * raised * p.high;
    // Spray is flat, and a wheel or a rail in it would cut it along a hard line. So it's drawn in
    // front of that, nearer by its own radius, and as much smaller: on the screen it's the same.
    let nearer = select(0.0, min(p.wide / distance(p.at, view.world_position), 0.5), sprays);
    let drawn = mix(world, view.world_position, nearer);
    out.position = position_world_to_clip(drawn);
    out.uv = corner;
    out.age = p.age;
    out.own = p.own;
    out.wave = p.wave;
    out.strength = p.strength;
    out.spray = select(0.0, 1.0, sprays);
    // By night the sky gives next to nothing: then water shows where the headlights reach it, and red
    // close behind the car.
    let car = 0.25 * (water.wheels[0].xyz + water.wheels[1].xyz + water.wheels[2].xyz + water.wheels[3].xyz);
    let back = 0.5 * (water.wheels[2].xyz + water.wheels[3].xyz);
    let ahead = normalize(car - back);
    let side = normalize(water.wheels[1].xyz - water.wheels[0].xyz);
    let off = drawn - car;
    out.beside = vec3<f32>(dot(off, side), dot(off, cross(side, ahead)) - MIDDLE, dot(off, ahead));
    let dark = smoothstep(0.3, 0.7, night());
    let behind = 1.0 / (1.0 + 1.6 * dot(world - back, world - back));
    // Drops have no side that's turned away: lit as what faces the lamp is.
    let lit = lamps(world, normalize(weather.lamps[0].place - world));
    let own = lit + dark * vec3<f32>(0.060, 0.005, 0.003) * behind;
    // Fine drops send most of the light on the way it was going: towards the sun they glow.
    let towards = max(dot(normalize(world - view.world_position), SUN), 0.0);
    let glow = select(0.0, 0.03 + 0.22 * pow(towards, 6.0), sprays);
    out.light = exposed(hazed(0.62 * sky_light(vec3<f32>(0.0, 1.0, 0.0)) + own + sun_light() * glow / 1.6, world));
    // Too faint to see: not drawn at all.
    if (p.strength < select(0.01, 0.03, sprays)) { out.position = vec4<f32>(0.0, 0.0, -1.0, 1.0); }
    return out;
}

/// Smooth noise, 0 to 1.
fn clouds(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let t = smoothstep(vec2<f32>(0.0), vec2<f32>(1.0), p - i);
    return mix(
        mix(hash(i), hash(i + vec2<f32>(1.0, 0.0)), t.x),
        mix(hash(i + vec2<f32>(0.0, 1.0)), hash(i + vec2<f32>(1.0, 1.0)), t.x),
        t.y,
    );
}

/// Mist is soft through and through, only thicker here and thinner there: a hard edge or a hole in it
/// looks like foam. Many faint ones together make the cloud.
fn mist(uv: vec2<f32>, ball: f32, own: f32, age: f32) -> f32 {
    let p = uv * 1.7 + vec2<f32>(own * 97.0, own * 53.0 - age * 1.2);
    let thick = 0.7 * clouds(p) + 0.3 * clouds(p * 2.3);
    return ball * (0.35 + 1.1 * thick);
}

/// The wave at a tyre's side: single drops, close together where it's young.
fn drops(uv: vec2<f32>, ball: f32, own: f32, age: f32) -> f32 {
    let q = uv * mix(9.0, 15.0, age) + own * 31.0;
    let fine = smoothstep(0.62, 0.95, clouds(q)) + 0.6 * smoothstep(0.66, 0.95, clouds(q * 1.9 + 7.0));
    return ball * (0.22 * (1.0 - age) + fine);
}

@fragment
fn fragment(in: Drop) -> @location(0) vec4<f32> {
    let x = in.uv.x;
    // A soft ball.
    let ball = clamp(1.0 - length(vec2<f32>(x, in.uv.y * 2.0 - 1.0)), 0.0, 1.0);
    // A ring that spreads on the wet road, and up to four droplets thrown up from it, no two alike.
    let across = vec2<f32>(x, (in.uv.y - 0.16) * 6.5) / (0.25 + 0.65 * in.age);
    var splash = smoothstep(0.35, 0.0, abs(length(across) - 0.9)) * (0.3 + 0.5 * hash(vec2<f32>(in.own * 613.0, 9.0)));
    for (var k = 0.0; k < 3.5; k += 1.0) {
        let a = hash(vec2<f32>(in.own * 911.0, k));
        let b = hash(vec2<f32>(k + 5.0, in.own * 733.0));
        // It leaves a little later than the ring, and some don't leave at all.
        let t = in.age * (1.0 + 0.5 * b) - 0.3 * a;
        let up = 0.14 + (1.2 + 2.2 * b) * t * (1.0 - t);
        let off = vec2<f32>(x - (a - 0.5) * (0.3 + 1.7 * in.age), in.uv.y - up);
        splash = max(splash, smoothstep(0.07 + 0.07 * b, 0.03, length(off)) * step(0.4, fract(a * 7.0 + b)) * step(0.0, t));
    }
    let soft = ball * ball * (3.0 - 2.0 * ball);
    let p = vec2<f32>(x, in.uv.y * 2.0 - 1.0);
    let cloud = mix(mist(p, soft, in.own, in.age), drops(p, soft, in.own, in.age), in.wave);
    let shape = mix(splash * 0.6, cloud, in.spray);
    let clear = select(1.0, smoothstep(0.0, FADES, length(max(abs(in.beside) - BODY, vec3<f32>(0.0)))), in.spray > 0.5);
    return vec4<f32>(in.light * mix(1.7, 1.6, in.spray), clamp(shape * in.strength * clear, 0.0, 1.0));
}
