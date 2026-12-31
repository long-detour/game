// Birds: birds.rs says where each is and how its wings stand; here they're put together.
// position: a point of a bird at home. uv: whose it is, and which part (0 body, 1 wing, 2 leg).
import bevy_pbr::render::{forward_io::{Vertex, decompress_vertex}, view_transformations::position_world_to_clip};
import long_detour::look::light::{SUN, PI, exposed, sun_light, sky_light, sunshine, lamps, hazed};

struct Bird {
    /// Its feet; how far up its wings are, radians.
    at: vec4<f32>,
    /// Where it looks; how far its wings are spread.
    ahead: vec4<f32>,
}
struct Flock {
    /// 1 for gulls.
    kind: vec4<f32>,
    birds: array<Bird>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<storage, read> flock: Flock;

/// Larger than life, to be seen from a fast car.
const SIZE: f32 = 1.35;
/// Gulls are larger than crows.
const GULL: f32 = 1.25;

struct Skin {
    @builtin(position) position: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) colour: vec3<f32>,
}

@vertex
fn vertex(packed: Vertex) -> Skin {
    var out: Skin;
    let v = decompress_vertex(packed, packed.instance_index);
    let bird = flock.birds[u32(v.uv.x + 0.5)];
    let spread = bird.ahead.w;
    var p = v.position;
    var n = v.normal;
    let far = abs(p.x);
    let side = sign(p.x);
    if (v.uv.y > 1.5) {
        // The legs are drawn in.
        p.y = mix(p.y, 0.13, spread);
    } else if (v.uv.y > 0.5) {
        // The hand follows the arm.
        let arm = bird.at.w;
        let hand = arm * 1.5 - 0.15;
        let bent = max(far - 0.24, 0.0);
        let inner = far - bent;
        let open = vec3<f32>(side * (cos(arm) * inner + cos(hand) * bent), p.y + sin(arm) * inner + sin(hand) * bent, p.z);
        let folded = vec3<f32>(side * (0.066 - 0.05 * far), 0.205 - 0.03 * (0.1 - p.z), p.z * 0.6 - far * 0.42 + 0.05);
        p = mix(folded, open, spread);
        let turn = select(arm, hand, bent > 0.0) * spread;
        n = vec3<f32>(-side * sin(turn), cos(turn), 0.0);
    }
    let level = normalize(vec3<f32>(bird.ahead.x, 0.0, bird.ahead.z) + vec3<f32>(0.0, 0.0, 0.00001));
    let ahead = select(normalize(bird.ahead.xyz), level, v.uv.y > 1.5);
    let right = normalize(cross(ahead, vec3<f32>(0.0, 1.0, 0.0)));
    let up = cross(right, ahead);
    // It tips over its feet.
    let hip = vec3<f32>(0.0, 0.13, 0.0);
    let q = p - hip;
    out.world = bird.at.xyz + (hip + right * q.x + up * q.y + ahead * q.z) * SIZE * mix(1.0, GULL, flock.kind.x);
    out.normal = right * n.x + up * n.y + ahead * n.z;
    out.position = position_world_to_clip(out.world);
    let wing = f32(v.uv.y > 0.5);
    let bare = f32(v.uv.y > 1.5 || v.position.z > 0.21);
    let crow = mix(vec3<f32>(0.022, 0.023, 0.028), vec3<f32>(0.03, 0.028, 0.026), bare);
    var gull = mix(vec3<f32>(0.95, 0.95, 0.93), vec3<f32>(0.80, 0.82, 0.85), wing);
    gull = mix(gull, vec3<f32>(0.03), smoothstep(0.45, 0.52, far));
    gull = mix(gull, vec3<f32>(0.62, 0.36, 0.05), bare);
    out.colour = mix(crow, gull, flock.kind.x);
    return out;
}

@fragment
fn fragment(in: Skin) -> @location(0) vec4<f32> {
    // The body is closed and its normals point out; a wing is seen from both sides.
    let n = normalize(in.normal);
    let sun = sunshine(vec4<f32>(in.world, 1.0), n, in.position.xy, 0.6);
    // Feathers let some light through, white ones more of it.
    let direct = max(dot(n, SUN), 0.0) + mix(0.3, 0.7, flock.kind.x) * max(-dot(n, SUN), 0.0);
    let c = in.colour * (sun_light() / PI * sun * direct + sky_light(n) * mix(1.0, 1.5, flock.kind.x) + lamps(in.world, n));
    return vec4<f32>(exposed(hazed(c, in.world)), 1.0);
}
