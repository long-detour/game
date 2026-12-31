// Trees too far for leaves: photographs that turn to face us. position: the foot. normal: half the
// width, which way the tree is turned, where it gives way to the near one. uv: corner.
// uv_b: sun on it, sun on its top. colour: tint; which picture to start from.
import bevy_pbr::render::{forward_io::{Vertex, VertexOutput, decompress_vertex}, mesh_functions, mesh_view_bindings::view, view_transformations::position_world_to_clip};
import long_detour::look::light::{SUN, sun_light, PI, exposed, sky_light, hazed};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var photo: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var photo_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var<uniform> leaf: vec4<f32>;

@vertex
fn vertex(packed: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let v = decompress_vertex(packed, packed.instance_index);
    let world = mesh_functions::get_world_from_local(packed.instance_index);
    let foot = mesh_functions::mesh_position_local_to_world(world, vec4<f32>(v.position, 1.0)).xyz;
    let to = view.world_position - foot;
    let flat_ = normalize(vec3<f32>(to.x, 0.0, to.z));
    let right = vec3<f32>(flat_.z, 0.0, -flat_.x);
    let half_ = v.normal.x;
    let near = length(to) < v.normal.z;
    let corner = v.uv;
    var p = foot + right * (corner.x * 2.0 - 1.0) * half_ + vec3<f32>(0.0, (1.0 - corner.y) * 2.0 * half_ - 0.02 * half_, 0.0);
    if (near) { p = foot; }
    out.world_position = vec4<f32>(p, 1.0);
    out.position = position_world_to_clip(p);
    // Round, as light sees it.
    out.world_normal = right * (corner.x * 2.0 - 1.0) * 1.1 + vec3<f32>(0.0, 0.9 - corner.y * 1.1, 0.0) + flat_ * 0.55;
    let turn = atan2(to.x, to.z) / 6.2831853 - v.normal.y;
    let shot = i32(floor(fract(turn + 0.125) * 4.0));
    out.uv = (vec2<f32>(f32(2 + shot % 2), f32(shot / 2)) + corner * 0.984 + 0.008) * vec2<f32>(0.25, 0.5);
    out.uv_b = v.uv_b;
    out.color = vec4<f32>(v.color.rgb, 1.0 - corner.y);
    return out;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let at = in.uv * leaf.yz;
    let lod = 0.5 * log2(max(max(dot(dpdx(at), dpdx(at)), dot(dpdy(at), dpdy(at))), 1e-6));
    let tex = textureSample(photo, photo_sampler, in.uv);
    let a = tex.a * (1.0 + max(lod, 0.0) * 0.03);
    let alpha = clamp((a - 0.50) / max(fwidth(a), 0.0001) + 0.5, 0.0, 1.0);
    if (alpha < 0.02) { discard; }
    let V = normalize(view.world_position - in.world_position.xyz);
    let n = normalize(in.world_normal);
    let sun = mix(in.uv_b.x, in.uv_b.y, smoothstep(0.1, 0.9, in.color.a));
    let into = max(dot(-V, SUN), 0.0);
    let front = max(dot(n, SUN) * 0.7 + 0.3, 0.0);
    // Lit from behind, a crown glows round its edge.
    let rim = 0.35 + 0.65 * smoothstep(0.35, 1.0, length(n.xy - V.xy * dot(n, V)));
    let through = leaf.x * (0.25 + 1.5 * pow(into, 4.0)) * rim;
    let c = in.color.rgb * tex.rgb * (sun_light() / PI * sun * (front * 0.8 + through * vec3<f32>(1.15, 1.08, 0.55)) + sky_light(n) * (0.35 + 0.5 * in.color.a));
    return vec4<f32>(exposed(hazed(c, in.world_position.xyz)), alpha);
}
