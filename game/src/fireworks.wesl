// Fireworks: fireworks.rs says when each shell went up, where it bursts and what it is; here its
// sparks fly. normal: which shell, which spark, and 1 for its light on the water. uv: from the
// spark's head to its tail, 0 to 1, and across it.
import bevy_pbr::render::{forward_io::{Vertex, decompress_vertex}, mesh_view_bindings::{view, globals}, view_transformations::position_world_to_clip};
import long_detour::look::light::{exposed, haze, hash, PI};

struct Shell {
    /// Where it bursts; seconds since it went up.
    at: vec4<f32>,
    /// 0 a ball, 1 a willow, 2 a ring, 3 a heart.
    colour: vec4<f32>,
    /// How far its sparks fly; a number of its own; 1 if it's there at all.
    more: vec4<f32>,
}
struct Show {
    /// Which way is right, seen from the road; how high the water is.
    right: vec4<f32>,
    shells: array<Shell>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<storage, read> show: Show;

const UP: f32 = 2.2;
const LIFE: f32 = 3.6;
const SPARKS: f32 = 120.0;
/// So many sparks are the tail on the way up.
const TAIL: f32 = 14.0;

struct Spark {
    @builtin(position) position: vec4<f32>,
    @location(0) at: vec2<f32>,
    @location(1) colour: vec3<f32>,
}

/// Which way a spark flies, at most 1 long.
fn way(shell: Shell, i: f32) -> vec3<f32> {
    let share = (i + 0.5) / SPARKS;
    let one = hash(vec2<f32>(i, shell.more.y));
    let kind = shell.colour.w;
    if (kind > 2.5) {
        let a = share * 2.0 * PI;
        let s = sin(a);
        let heart = vec2<f32>(16.0 * s * s * s, 13.0 * cos(a) - 5.0 * cos(2.0 * a) - 2.0 * cos(3.0 * a) - cos(4.0 * a)) / 16.0;
        return (show.right.xyz * heart.x + vec3<f32>(0.0, heart.y, 0.0)) * (0.80 + 0.03 * one);
    }
    let a = i * 2.39996;
    if (kind > 1.5) {
        // Tipped a little, each another way.
        let tip = shell.more.y;
        let flat_ = vec3<f32>(cos(a), 0.0, sin(a));
        return normalize(flat_ + vec3<f32>(0.0, flat_.x * sin(tip) * 0.7 + flat_.z * cos(tip) * 0.7, 0.0)) * (0.94 + 0.06 * one);
    }
    // Every third one flies half as far: a ball inside the ball.
    let inner = select(1.0, 0.5, u32(i) % 3u == 0u);
    let y = 1.0 - 2.0 * share;
    let r = sqrt(max(1.0 - y * y, 0.0));
    return vec3<f32>(cos(a) * r, y, sin(a) * r) * (0.86 + 0.14 * one) * inner;
}

fn place(shell: Shell, i: f32, t: f32) -> vec3<f32> {
    let willow = f32(shell.colour.w > 0.5 && shell.colour.w < 1.5);
    let flown = 1.0 - exp(-t * mix(1.9, 1.25, willow));
    let falls = mix(1.3, 3.6, willow) * t * t;
    return shell.at.xyz + way(shell, i) * shell.more.x * flown - vec3<f32>(0.0, falls, 0.0);
}

/// On its way up, `t` seconds after it was lit: fast at first, and slower.
fn climb(shell: Shell, t: f32) -> vec3<f32> {
    let left = 1.0 - clamp(t / UP, 0.0, 1.0);
    let high = shell.at.y - show.right.w;
    return shell.at.xyz - vec3<f32>(0.0, high * left * left, 0.0) + show.right.xyz * (left * 9.0 * sin(shell.more.y));
}

/// Where on the water one sees the mirror image of `p`.
fn mirrored(p: vec3<f32>) -> vec3<f32> {
    let eye = view.world_position;
    let water = show.right.w;
    let high = max(eye.y - water, 0.2);
    let over = max(p.y - water, 0.1);
    let m = mix(eye, p, high / (high + over));
    return vec3<f32>(m.x, water + 0.03, m.z);
}

@vertex
fn vertex(packed: Vertex) -> Spark {
    var out: Spark;
    let v = decompress_vertex(packed, packed.instance_index);
    let shell = show.shells[u32(v.normal.x + 0.5)];
    let i = v.normal.y;
    let eye = view.world_position;
    let age = shell.at.w;
    let t = age - UP;
    var head: vec3<f32>;
    var tail: vec3<f32>;
    var bright = 0.0;
    var colour = shell.colour.rgb;
    var wide = 0.5;
    if (t < 0.0) {
        let back = age - i * 0.045;
        head = climb(shell, back);
        tail = climb(shell, back - 0.06);
        colour = vec3<f32>(1.0, 0.55, 0.22);
        bright = f32(i < TAIL && back > 0.0) * (1.0 - i / TAIL) * 0.12 * (0.3 + 0.7 * (1.0 - age / UP));
    } else {
        let willow = f32(shell.colour.w > 0.5 && shell.colour.w < 1.5);
        head = place(shell, i, t);
        tail = place(shell, i, max(t - mix(0.34, 0.75, willow), 0.0));
        // Each goes out at its own time. It swells as gently as it fades.
        let life = LIFE * (0.72 + 0.28 * hash(vec2<f32>(i, 7.0)));
        let left = max(1.0 - t / life, 0.0);
        bright = smoothstep(0.0, 0.45, t) * left * sqrt(left) * mix(1.5, 0.8, willow);
        colour = mix(colour, vec3<f32>(1.0, 0.72, 0.40), 0.5 * smoothstep(0.35, 0.0, t) + 0.12 * (1.0 - left));
        wide = 0.62;
    }
    bright *= shell.more.z * haze(head).a;
    let far = distance(head, eye);
    // Never thinner than about a pixel.
    wide = max(wide, far * 0.0026);
    var p: vec3<f32>;
    if (v.normal.z < 0.5) {
        let along = normalize(head - tail + vec3<f32>(0.0, 0.001, 0.0));
        let side = normalize(cross(along, eye - head));
        p = mix(head + along * wide, tail - along * wide, v.uv.x) + side * v.uv.y * wide;
    } else {
        let a = mirrored(head);
        let b = mirrored(tail);
        let near = distance(a, eye) / far;
        let to = normalize(vec3<f32>(eye.x - a.x, 0.0, eye.z - a.z));
        let side = vec3<f32>(to.z, 0.0, -to.x);
        // The ripples pull it apart, mostly towards you.
        let wave = sin(a.x * 1.9 + a.z * 1.3 + globals.time * 1.7 + i) + sin(a.z * 2.7 - a.x * 0.8 - globals.time * 1.3);
        let drawn = distance(a, eye) * 0.055;
        p = mix(a + to * drawn, b - to * drawn, v.uv.x) + side * (v.uv.y * wide * near * 1.7 + wave * wide * near * 0.8);
        bright *= 0.30 + 0.12 * wave;
    }
    out.at = v.uv;
    out.colour = colour * bright;
    out.position = position_world_to_clip(p);
    if (v.normal.z > 0.5) { out.position.z *= 1.003; }
    // Nothing to see: nothing to draw.
    if (bright <= 0.001) { out.position = vec4<f32>(0.0, 0.0, -1.0, 1.0); }
    return out;
}

@fragment
fn fragment(in: Spark) -> @location(0) vec4<f32> {
    // A thin one is also looked at just past its edge: never less than nothing.
    let across = max(1.0 - in.at.y * in.at.y, 0.0);
    let along = smoothstep(-0.02, 0.12, in.at.x) * clamp(1.0 - in.at.x, 0.0, 1.0);
    return vec4<f32>(exposed(in.colour * across * along * 26.0), 0.0);
}
