// The windows of a car, as Bevy draws them, and cracked once the car was hit hard enough.
import bevy_pbr::render::{
    mesh_functions,
    forward_io::{Vertex, VertexOutput, FragmentOutput, decompress_vertex},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    view_transformations::position_world_to_clip,
};
import long_detour::look::bent::{bend, bent, moved};

/// How far, in metres, the end of a car goes in before its big window cracks, and how much further
/// until it's all white. A door gives less, and its window is of the kind that crumbles.
const END: vec2<f32> = vec2<f32>(0.15, 0.35);
const DOOR: vec2<f32> = vec2<f32>(0.07, 0.10);

/// How badly a pane is cracked, 0 to 1, and how far to the side it was hit.
fn cracked(car: u32, pane: vec4<f32>) -> vec2<f32> {
    if (pane.z > 0.5) {
        let door = moved(car, vec3<f32>(bent.high.x * pane.w, 0.7, pane.x)).xyz;
        return vec2<f32>(clamp((length(door) - DOOR.x) / DOOR.y, 0.0, 1.0), 0.0);
    }
    let end = select(bent.low.z, bent.high.z, pane.w > 0.0);
    let left = length(moved(car, vec3<f32>(-0.6, 0.7, end)).xyz);
    let middle = length(moved(car, vec3<f32>(0.0, 0.7, end)).xyz);
    let right = length(moved(car, vec3<f32>(0.6, 0.7, end)).xyz);
    let most = max(middle, max(left, right));
    return vec2<f32>(clamp((most - END.x) / END.y, 0.0, 1.0), (right - left) / max(most, 0.01));
}

@vertex
fn vertex(packed: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let i = packed.instance_index;
    let v = decompress_vertex(packed, i);
    let metal = bend(i, v.position, v.normal, vec4<f32>(1.0));
    let world = mesh_functions::get_world_from_local(i);
    out.world_position = mesh_functions::mesh_position_local_to_world(world, vec4<f32>(metal.position, 1.0));
    out.world_normal = mesh_functions::mesh_normal_local_to_world(metal.normal, i);
    out.position = position_world_to_clip(out.world_position.xyz);
    // The mesh says, as its colour, which pane this is: see `pane` in car_body/shape.rs.
    let pane = v.color;
    let tag = mesh_functions::get_tag(i);
    out.color = vec4<f32>(0.0);
    if (tag > 0u) {
        let hit = cracked((tag & 255u) - 1u, pane);
        let along = select(v.position.x, v.position.z, pane.z > 0.5) - pane.x;
        // One in the middle of the car is wide enough to be hit on one side.
        let aside = select(0.0, 0.3 * hit.y, abs(pane.x) < 0.01);
        // The big ones lean: longer than they are high.
        let up = (v.position.y - pane.y) * select(1.8, 1.0, pane.z > 0.5);
        out.color = vec4<f32>(along - aside, up, hit.x, pane.z);
    }
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = i;
    return out;
}

fn dice(at: vec2<f32>) -> vec2<f32> {
    let p = fract(at.xyx * vec3<f32>(0.1031, 0.1030, 0.0973));
    let q = p + dot(p, p.yzx + 33.33);
    return fract((q.xx + q.yz) * q.zy);
}

/// 1 on a line, 0 beside it. One thinner than a pixel gets fainter instead of flickering.
fn line(away: f32, width: f32, pixel: f32) -> f32 {
    return (1.0 - smoothstep(0.3, 1.0, away / max(width, pixel))) * min(0.25 + width / pixel, 1.0);
}

/// Goes from side to side in straight pieces, -1 to 1.
fn jagged(which: f32, along: f32) -> f32 {
    let i = floor(along);
    let a = dice(vec2<f32>(which + 3.0, i)).x;
    let b = dice(vec2<f32>(which + 3.0, i + 1.0)).x;
    return mix(a, b, along - i) * 2.0 - 1.0;
}

/// Cracks outward, `count` of them all round, no two alike.
fn spokes(turn: f32, r: f32, count: f32, reach: f32, pixel: f32) -> f32 {
    let nearest = round(turn * count);
    let which = nearest % count;
    let own = dice(vec2<f32>(which, count));
    // Metres to the side: more the further out, never into its neighbour.
    let bow = (own.x - 0.5) * 0.5 + 0.15 * jagged(which + count, r * 15.0);
    let away = abs(turn * count - nearest - bow * smoothstep(0.0, 0.12, r)) * r * 6.28318 / count;
    let far = reach * (0.35 + 0.9 * own.y * own.y);
    return line(away, 0.0011, pixel) * (1.0 - smoothstep(far * 0.8, far, r)) * (0.55 + 0.45 * own.x);
}

/// Laminated glass: long cracks from where it was hit, and short pieces of ring between them.
fn web(p: vec2<f32>, bad: f32, pixel: f32) -> f32 {
    let r = length(p);
    let turn = atan2(p.y, p.x) / 6.28318 + 0.5;
    let reach = 0.35 + 1.1 * bad;
    let long = max(spokes(turn, r, 13.0, reach, pixel), spokes(turn, r, 29.0, reach * 0.55, pixel));
    // The rings: straight from crack to crack, further apart the further out, many of them missing.
    let part = floor(turn * 21.0);
    let slant = (dice(vec2<f32>(part, 5.0)) - 0.5) * vec2<f32>(1.0, 1.4);
    let rings = sqrt(r) * 13.0 + slant.x + slant.y * (turn * 21.0 - part - 0.5);
    let which = round(rings);
    let there = step(dice(vec2<f32>(part, which + 11.0)).x, 0.75 - r / reach);
    let ring = there * line(abs(rings - which) * 2.0 * sqrt(max(r, 0.001)) / 13.0, 0.0009, pixel);
    // Ground to crumbs in the middle.
    let ground = 1.0 - smoothstep(0.02, 0.05 + 0.13 * bad, r + 0.03 * jagged(1.0, turn * 24.0));
    var crushed = 0.0;
    if (ground > 0.0) { crushed = ground * crumbs(p * 1.8, pixel * 1.8); }
    let haze = 0.10 * bad * (1.0 - smoothstep(0.0, reach * 0.7, r));
    return clamp(max(max(long, 0.8 * ring), crushed) + haze, 0.0, 1.0);
}

/// Hardened glass goes all at once, into crumbs that still hang together.
fn crumbs(p: vec2<f32>, pixel: f32) -> f32 {
    const EACH: f32 = 0.022;
    let at = p / EACH;
    let cell = floor(at);
    var near = vec2<f32>(9.0);
    for (var i = 0u; i < 9u; i++) {
        let c = cell + vec2<f32>(f32(i % 3u), f32(i / 3u)) - 1.0;
        let d = distance(at, c + dice(c + 40.0));
        near = select(vec2<f32>(near.x, min(near.y, d)), vec2<f32>(d, near.x), d < near.x);
    }
    return 0.35 + 0.5 * line((near.y - near.x) * 0.5 * EACH, 0.0016, pixel);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    let p = in.color.xy;
    let bad = in.color.z;
    let pixel = max(length(fwidth(p)) * 0.7, 1e-5);
    var glass = in;
    glass.color = vec4<f32>(1.0);
    var pbr = pbr_input_from_standard_material(glass, is_front);
    if (!is_front) {
        // From inside one looks through it, not at it. The light on its cracks still comes from outside.
        pbr.material.base_color.a = 0.06;
        pbr.material.reflectance = vec3<f32>(0.1);
    }
    if (bad > 0.0) {
        var white = 0.0;
        if (in.color.w > 0.5) { white = crumbs(p, pixel); } else { white = web(p, bad, pixel); }
        pbr.material.base_color = mix(pbr.material.base_color, vec4<f32>(0.72, 0.78, 0.78, 0.95), white);
        pbr.material.perceptual_roughness = mix(pbr.material.perceptual_roughness, 0.6, white);
    }
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr, apply_pbr_lighting(pbr));
    return out;
}
