// What shines on a train far off. normal.x: 1 a window (y: which side it looks to, z: how bright),
// 2 the lamp in front, 3 the red one behind, 4 a streak on the water (y: how high over it the light
// is, z: how bright). uv: across and up, or along the streak and across it.
import bevy_pbr::render::{forward_io::{Vertex, decompress_vertex}, mesh_functions, mesh_view_bindings::{view, globals}, view_transformations::position_world_to_clip};
import long_detour::look::light::{exposed, haze, night, cloud};

const WARM: vec3<f32> = vec3<f32>(1.0, 0.66, 0.30);
const LAMP: vec3<f32> = vec3<f32>(1.0, 0.88, 0.66);

struct Light {
    @builtin(position) position: vec4<f32>,
    @location(0) at: vec2<f32>,
    @location(1) kind: f32,
    @location(2) bright: f32,
    @location(3) world: vec3<f32>,
}

@vertex
fn vertex(packed: Vertex) -> Light {
    var out: Light;
    let v = decompress_vertex(packed, packed.instance_index);
    let world = mesh_functions::get_world_from_local(packed.instance_index);
    var p = mesh_functions::mesh_position_local_to_world(world, vec4<f32>(v.position, 1.0)).xyz;
    let eye = view.world_position;
    let kind = v.normal.x;
    let dark = max(smoothstep(0.1, 0.6, night()), 0.6 * smoothstep(0.6, 1.0, cloud()));
    out.at = v.uv;
    out.kind = kind;
    out.bright = 1.0;
    if (kind < 1.5) {
        let out_ = mesh_functions::mesh_normal_local_to_world(vec3<f32>(v.normal.y, 0.0, 0.0), packed.instance_index);
        out.bright = v.normal.z * (0.12 + 0.88 * dark) * step(0.0, dot(out_, eye - p));
    } else if (kind < 3.5) {
        let to = eye - p;
        let far = length(to);
        let right = normalize(vec3<f32>(to.z, 0.0, -to.x));
        let up = normalize(cross(to, right));
        let ahead = mesh_functions::mesh_normal_local_to_world(vec3<f32>(0.0, 0.0, select(1.0, -1.0, kind < 2.5)), packed.instance_index);
        // It shines ahead, and a little to every side.
        out.bright = (0.25 + 0.75 * dark) * (0.25 + 0.75 * max(dot(ahead, to) / far, 0.0));
        p += (right * v.uv.x + up * v.uv.y) * (1.0 + far * select(0.004, 0.010, kind < 2.5));
    } else {
        let to = vec3<f32>(eye.x - p.x, 0.0, eye.z - p.z);
        let far = length(to);
        let high = max(eye.y - p.y, 0.3);
        // Brightest where still water would mirror it; ripples draw it out both ways.
        let mirror = v.normal.y / (v.normal.y + high);
        let here = mix(0.02, min(mirror * 3.0 + 0.05, 0.97), v.uv.x);
        let tilt = v.normal.y / (here * far) - high / ((1.0 - here) * far);
        out.bright = v.normal.z * dark * exp(-tilt * tilt * 220.0) * sin(3.14159 * min(v.uv.x * 1.05, 1.0));
        let side = vec3<f32>(to.z, 0.0, -to.x) / far;
        p += to * here + side * v.uv.y * (0.55 + 0.9 * here) + vec3<f32>(0.0, 0.03, 0.0);
    }
    out.bright *= haze(p).a;
    out.world = p;
    if (out.bright < 0.001) { p = eye; }
    out.position = position_world_to_clip(p);
    if (kind > 3.5) { out.position.z *= 1.004; }
    return out;
}

@fragment
fn fragment(in: Light) -> @location(0) vec4<f32> {
    var c = vec3<f32>(0.0);
    if (in.kind < 1.5) {
        c = WARM * 2.4;
    } else if (in.kind < 3.5) {
        let r = length(in.at);
        let edge = max(1.0 - r, 0.0);
        let lamp = 5.0 * smoothstep(0.25, 0.08, r) + 0.10 * edge * edge * edge / (0.02 + r * r);
        c = select(vec3<f32>(1.0, 0.06, 0.03) * 0.6, LAMP, in.kind < 2.5) * lamp;
    } else {
        let body = max(1.0 - in.at.y * in.at.y, 0.0);
        // It breaks up, slowly, as the water moves.
        let p = in.world.xz;
        let waves = sin(p.x * 0.9 + 2.0 * sin(p.y * 0.35 + globals.time * 0.8) + globals.time * 1.3);
        c = WARM * body * (0.75 + 0.45 * waves) * 0.55;
    }
    return vec4<f32>(exposed(c * in.bright), 0.0);
}
