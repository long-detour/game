// Trees, bushes and grass near the road. uv: into the photographs, or below 0 for wood, which has
// its own colour. colour: tint, and how open to the sky. uv_b: how far it sways; sun past the hills.
import bevy_pbr::render::{mesh_functions, forward_io::{Vertex, VertexOutput, decompress_vertex}, mesh_view_bindings::{view, globals}, view_transformations::position_world_to_clip};
import long_road::look::light::{SUN, SUN_LIGHT, PI, exposed, sky_light, sunshine, hazed, noise};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var photo: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var photo_sampler: sampler;
/// x: how much light comes through a leaf. y: the photograph's side in pixels.
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var<uniform> leaf: vec4<f32>;

@vertex
fn vertex(packed: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let v = decompress_vertex(packed, packed.instance_index);
    let world = mesh_functions::get_world_from_local(packed.instance_index);
    var p = mesh_functions::mesh_position_local_to_world(world, vec4<f32>(v.position, 1.0));
    let t = globals.time;
    let gust = 0.4 + 0.6 * sin(dot(p.xz, vec2<f32>(0.05, 0.03)) - t * 0.8);
    let sway = v.uv_b.x * (0.16 * gust + 0.07 * sin(t * 2.3 + p.x * 0.7 + p.z * 0.9));
    p.x += sway;
    p.z += sway * 0.5;
    out.world_position = p;
    out.position = position_world_to_clip(p.xyz);
    out.world_normal = mesh_functions::mesh_normal_local_to_world(v.normal, packed.instance_index);
    out.uv = v.uv;
    // The tag: sun past the hills, and a shade of its own.
    let tag = mesh_functions::get_tag(packed.instance_index);
    out.uv_b = vec2<f32>(v.uv_b.x, v.uv_b.y * f32(tag & 255u) / 255.0);
    out.color = vec4<f32>(v.color.rgb * f32(tag >> 8u) / 100.0, v.color.a);
    return out;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let V = normalize(view.world_position - in.world_position.xyz);
    let n = normalize(in.world_normal + vec3<f32>(0.0, 0.0001, 0.0));
    let size = vec2<f32>(leaf.y, leaf.z);
    let at = in.uv * size;
    let lod = 0.5 * log2(max(max(dot(dpdx(at), dpdx(at)), dot(dpdy(at), dpdy(at))), 1e-6));
    let photo_ = textureSample(photo, photo_sampler, in.uv);
    var base = max(in.color.rgb, vec3<f32>(0.0));
    var alpha = 1.0;
    let wood = in.uv.x < -0.5;
    if (!wood) {
        base *= photo_.rgb;
        // Small pictures lose their thin parts: make up for it, then sharpen the edge for coverage.
        let a = photo_.a * (1.0 + max(lod, 0.0) * 0.12);
        alpha = clamp((a - 0.42) / max(fwidth(a), 0.0001) + 0.5, 0.0, 1.0);
        if (alpha < 0.02) { discard; }
    } else {
        let q = in.world_position;
        base *= 0.65 + 0.7 * noise(vec2<f32>((q.x + q.z) * 23.0, q.y * 3.1));
    }
    let open = clamp(in.color.a, 0.0, 1.0);
    let sun = in.uv_b.y * sunshine(in.world_position, n, in.position.xy, 1.0);
    let nl = dot(n, SUN);
    // A crown lets light round and through: wrap it, and add what shines through towards us.
    let front = select(max(nl * 0.7 + 0.3, 0.0), max(nl, 0.0), wood);
    let into = max(dot(-V, SUN), 0.0);
    let through = select(leaf.x * (0.30 + 1.6 * pow(into, 4.0)), 0.0, wood);
    let glow = vec3<f32>(1.15, 1.08, 0.55);
    var c = base * (SUN_LIGHT / PI * sun * (front + through * glow) * (0.35 + 0.65 * open) + sky_light(n) * open);
    return vec4<f32>(exposed(hazed(c, in.world_position.xyz)), alpha);
}
