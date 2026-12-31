// A campfire: three sheets of flame that turn to whoever looks, and the light it throws on the ground.
// uv: where on the sheet, -1 to 1. normal.x: 0 is the ground, 1 to 3 a sheet of flame.
import bevy_pbr::render::{forward_io::{Vertex, decompress_vertex}, mesh_functions, mesh_view_bindings::{view, globals}, view_transformations::position_world_to_clip};
import long_detour::look::light::{exposed, haze, noise, night, cloud};

struct Fire {
    @builtin(position) position: vec4<f32>,
    @location(0) at: vec2<f32>,
    @location(1) kind: f32,
    @location(2) clear: f32,
}

/// Brighter and darker, slowly and only a little: nobody should have to look away.
fn breath() -> f32 {
    let t = globals.time;
    return 0.90 + 0.06 * sin(t * 5.1) + 0.04 * sin(t * 8.3 + 1.0);
}

@vertex
fn vertex(packed: Vertex) -> Fire {
    var out: Fire;
    let v = decompress_vertex(packed, packed.instance_index);
    let world = mesh_functions::get_world_from_local(packed.instance_index);
    var p = mesh_functions::mesh_position_local_to_world(world, vec4<f32>(v.position, 1.0)).xyz;
    if (v.normal.x > 0.5) {
        let to = view.world_position - p;
        let right = normalize(vec3<f32>(to.z, 0.0, -to.x) + vec3<f32>(0.0001, 0.0, 0.0));
        let size = 1.15 - 0.2 * v.normal.x;
        let aside = (v.normal.x - 2.0) * 0.09;
        p += right * (v.uv.x * 0.36 * size + aside) + vec3<f32>(0.0, 0.06 + (v.uv.y * 0.5 + 0.5) * 1.05 * size, 0.0);
    }
    out.at = v.uv;
    out.kind = v.normal.x;
    out.clear = haze(p).a;
    out.position = position_world_to_clip(p);
    // The drawn ground is a little coarser than the real one, and mustn't cover its own light.
    if (v.normal.x < 0.5) { out.position.z *= 1.03; }
    return out;
}

@fragment
fn fragment(in: Fire) -> @location(0) vec4<f32> {
    if (in.kind < 0.5) {
        // By day the sun outshines it.
        let r = length(in.at);
        let falls = max(1.0 - r, 0.0);
        let light = falls * falls / (0.12 + 3.5 * r * r) * (0.12 + 0.88 * max(night(), cloud() * 0.6));
        return vec4<f32>(exposed(vec3<f32>(0.50, 0.17, 0.035) * light * breath() * in.clear * 0.30), 0.0);
    }
    let t = globals.time * (0.9 + 0.13 * in.kind) + in.kind * 7.0;
    let up = in.at.y * 0.5 + 0.5;
    // It licks upwards, and frays the more the higher it gets.
    let sway = (noise(vec2<f32>(up * 1.7 - t * 1.6, in.kind * 9.0)) - 0.5) * 0.9 * up;
    let x = in.at.x + sway;
    let torn = noise(vec2<f32>(x * 2.6 + in.kind * 5.0, up * 2.4 - t * 2.3)) * 0.65
        + noise(vec2<f32>(x * 6.0, up * 5.5 - t * 3.9)) * 0.35;
    let wide = (1.0 - up) * (0.55 + 0.45 * smoothstep(0.0, 0.16, up));
    let body = 1.0 - abs(x) / max(wide, 0.01);
    let heat = clamp(body * 1.25 - torn * (0.25 + 1.15 * up), 0.0, 1.0) * smoothstep(0.0, 0.05, up);
    let colour = mix(vec3<f32>(1.5, 0.22, 0.02), vec3<f32>(4.6, 2.3, 0.62), smoothstep(0.12, 0.7, heat));
    return vec4<f32>(exposed(colour * smoothstep(0.0, 0.25, heat) * 0.8 * in.clear), 0.0);
}
