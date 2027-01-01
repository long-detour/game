// Cars, as Bevy draws them, but bent, and yours with the dirt it has gathered.
import bevy_pbr::render::{
    mesh_functions,
    forward_io::{Vertex, VertexOutput, FragmentOutput, decompress_vertex},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
    pbr_types::STANDARD_MATERIAL_FLAGS_UNLIT_BIT,
    view_transformations::position_world_to_clip,
};
import long_detour::look::bent::{bend, bent};
import long_detour::look::stuff::{stuff, flakes, weave, grain, creases, pile, brushed};

struct Car {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) color: vec4<f32>,
    /// Where on the car, metres, before it was bent; 1 on yours.
    @location(3) on: vec4<f32>,
    @location(4) @interpolate(flat) instance: u32,
}

@vertex
fn vertex(packed: Vertex) -> Car {
    var out: Car;
    let i = packed.instance_index;
    let v = decompress_vertex(packed, i);
    let metal = bend(i, v.position, v.normal, v.color);
    let world = mesh_functions::get_world_from_local(i);
    out.world_position = mesh_functions::mesh_position_local_to_world(world, vec4<f32>(metal.position, 1.0));
    out.world_normal = mesh_functions::mesh_normal_local_to_world(metal.normal, i);
    out.position = position_world_to_clip(out.world_position.xyz);
    out.color = metal.colour;
    out.instance = i;
    // Bumpers are made round their own middle.
    let tag = mesh_functions::get_tag(i);
    let part = (tag >> 8u) & 255u;
    var at = v.position;
    if (part == 1u) { at += vec3<f32>(0.0, bent.low.w, bent.low.z); }
    if (part == 2u) { at += vec3<f32>(0.0, bent.high.w, bent.high.z); }
    out.on = vec4<f32>(at, select(0.0, 1.0, (tag & 255u) == 1u));
    return out;
}

fn dice(p: vec3<f32>) -> f32 {
    var q = fract(p * 0.1031);
    q += dot(q, q.zyx + 31.32);
    return fract((q.x + q.y) * q.z);
}

fn blots(p: vec3<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let e = vec2<f32>(0.0, 1.0);
    let low = mix(mix(dice(i), dice(i + e.yxx), u.x), mix(dice(i + e.xyx), dice(i + e.yyx), u.x), u.y);
    let high = mix(mix(dice(i + e.xxy), dice(i + e.yxy), u.x), mix(dice(i + e.xyy), dice(i + e.yyy), u.x), u.y);
    return mix(low, high, u.z);
}

/// How much dust and how much mud is here, 0 to 1. The wheels throw it up behind them, and most of
/// it stays low.
fn soiled(at: vec3<f32>) -> vec2<f32> {
    const WHEELS: f32 = 1.275;
    let behind = at.z + vec2<f32>(WHEELS, -WHEELS);
    // From just before a wheel to a metre behind it.
    let plumes = smoothstep(vec2<f32>(-0.45), vec2<f32>(0.15), behind) * (1.0 - smoothstep(vec2<f32>(0.3), vec2<f32>(1.2), behind));
    let plume = max(plumes.x, plumes.y);
    let tail = smoothstep(1.7, 2.1, at.z);
    let low = 1.0 - smoothstep(0.25, 1.05, at.y);
    let rough = blots(at * 5.0) * 0.6 + blots(at * 19.0) * 0.4;
    let dust = bent.dirt.x * (0.13 + 0.42 * low + 0.30 * plume * low + 0.30 * tail) * (0.45 + 1.1 * rough);
    let reach = bent.dirt.y * (0.10 + low * low * (0.55 + 0.75 * plume) + 0.2 * tail * low);
    let spots = blots(at * 34.0) * 0.55 + rough * 0.45;
    return clamp(vec2<f32>(dust, smoothstep(0.98, 0.80, spots + 0.75 - reach * 0.85)), vec2<f32>(0.0), vec2<f32>(0.95, 0.97));
}

/// How much of the sky's light comes back from direction `r`, 0 to 1. Only the sky is in the picture
/// that paint mirrors, so the road, the verge and the trees beside it have to be taken out of it.
fn skyline(at: vec3<f32>, r: vec3<f32>) -> f32 {
    // Where the line of sight meets the trees, some metres off: they slide along the car as it drives.
    let away = at.xz + r.xz * (11.0 / max(length(r.xz), 0.25));
    let trees = blots(vec3<f32>(away * 0.16, 3.0)) * 0.7 + blots(vec3<f32>(away * 0.7, 8.0)) * 0.3;
    let top = 0.02 + 0.50 * trees * trees;
    return mix(0.16, 1.0, smoothstep(top - 0.07, top + 0.07, r.y));
}

@fragment
fn fragment(in: Car, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var v: VertexOutput;
    v.position = in.position;
    v.world_position = in.world_position;
    v.world_normal = in.world_normal;
    v.color = in.color;
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    v.instance_index = in.instance;
    var pbr = pbr_input_from_standard_material(v, is_front);
    pbr.material.base_color = alpha_discard(pbr.material.flags, pbr.material.alpha_cutoff, pbr.material.base_color);
    let made = stuff(in.color.a);
    let pixel = max(length(dpdx(in.on.xyz)), length(dpdy(in.on.xyz)));
    let facing = max(dot(pbr.N, pbr.V), 0.0);
    if (pbr.material.clearcoat > 0.5 && pbr.material.metallic > 0.0) {
        // The flakes lie under the clear coat, which stays smooth. Seen from the side there's more
        // pigment than metal in the way, so the colour is deeper.
        pbr.N = normalize(pbr.N + flakes(in.on.xyz, pixel));
        pbr.material.base_color = vec4<f32>(pbr.material.base_color.rgb * mix(0.55, 1.15, facing), pbr.material.base_color.a);
    } else if (made.kind == 1u) {
        pbr.material.perceptual_roughness = 0.72;
        pbr.material.reflectance = vec3<f32>(0.32);
    } else if (made.kind == 2u) {
        let thread = weave(in.on.xyz, in.world_normal, pixel);
        pbr.N = normalize(pbr.N + thread.xyz);
        // Loose fibres catch the light round the edge.
        let fuzz = 1.0 + 1.6 * pow(1.0 - facing, 3.0);
        pbr.material.base_color = vec4<f32>(pbr.material.base_color.rgb * (1.15 - 0.6 * thread.w) * fuzz, pbr.material.base_color.a);
        pbr.material.perceptual_roughness = 1.0;
        pbr.material.reflectance = vec3<f32>(0.08);
    } else if (made.kind == 3u) {
        pbr.N = normalize(pbr.N + grain(in.on.xyz, pixel));
        pbr.material.perceptual_roughness = 0.82;
        pbr.material.reflectance = vec3<f32>(0.20);
    } else if (made.kind == 4u) {
        let skin = creases(in.on.xyz, in.world_normal, pixel);
        pbr.N = normalize(pbr.N + skin.xyz);
        pbr.material.base_color = vec4<f32>(pbr.material.base_color.rgb * (1.08 - 0.4 * skin.w), pbr.material.base_color.a);
        // Where it's stretched it has worn a little smoother.
        pbr.material.perceptual_roughness = mix(0.64, 0.80, blots(in.on.xyz * 9.0));
        pbr.material.reflectance = vec3<f32>(0.25);
    } else if (made.kind == 5u) {
        let tuft = pile(in.on.xyz, in.world_normal, pixel);
        pbr.N = normalize(pbr.N + tuft.xyz);
        pbr.material.base_color = vec4<f32>(pbr.material.base_color.rgb * (1.3 - 0.9 * tuft.w), pbr.material.base_color.a);
        pbr.material.perceptual_roughness = 1.0;
        pbr.material.reflectance = vec3<f32>(0.03);
    } else if (made.kind == 6u) {
        pbr.N = normalize(pbr.N + brushed(in.on.xyz, pixel));
        pbr.material.metallic = 1.0;
        pbr.material.perceptual_roughness = 0.48;
    }
    // Paint has a clear coat, and chrome is all metal. Nothing sticks to the seats.
    if (in.on.w > 0.5 && bent.dirt.x + bent.dirt.y > 0.0 && (pbr.material.clearcoat > 0.5 || pbr.material.metallic > 0.9)) {
        let dirt = soiled(in.on.xyz);
        let most = max(dirt.x, dirt.y);
        let colour = mix(vec3<f32>(0.34, 0.255, 0.165), vec3<f32>(0.075, 0.050, 0.030), dirt.y);
        pbr.material.base_color = vec4<f32>(mix(pbr.material.base_color.rgb, colour, most), pbr.material.base_color.a);
        pbr.material.perceptual_roughness = mix(pbr.material.perceptual_roughness, 0.92, most);
        pbr.material.metallic *= 1.0 - most;
        pbr.material.clearcoat *= 1.0 - most;
    }
    if (pbr.material.clearcoat > 0.5 || pbr.material.metallic > 0.5) {
        pbr.specular_occlusion = skyline(in.world_position.xyz, reflect(-pbr.V, normalize(in.world_normal)));
    }
    var out: FragmentOutput;
    if ((pbr.material.flags & STANDARD_MATERIAL_FLAGS_UNLIT_BIT) == 0u) {
        out.color = apply_pbr_lighting(pbr);
    } else {
        out.color = pbr.material.base_color;
    }
    // Hardly any light gets into the gaps between the panels.
    out.color = vec4<f32>(out.color.rgb * made.open, out.color.a);
    out.color = main_pass_post_lighting_processing(pbr, out.color);
    return out;
}
