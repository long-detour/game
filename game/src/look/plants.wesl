// Trees, bushes and grass near the road. uv: into the photographs, or below 0 for wood, which has
// its own colour. colour: tint, and how open to the sky. uv_b: how far it sways; sun past the hills.
import bevy_pbr::render::{mesh_functions, forward_io::{Vertex, decompress_vertex}, mesh_view_bindings::{view, globals}, view_transformations::position_world_to_clip};
import long_detour::look::light::{SUN, sun_light, PI, exposed, sky_light, sunshine, haze, lamps, weather};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var photo: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var photo_sampler: sampler;
/// How much light comes through a leaf; the photograph's size in pixels; 1 for grass, 0.25 for bushes.
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var<uniform> leaf: vec4<f32>;

/// Light and haze are worked out at the corners: these cover each other many times over, so each
/// pixel does only what it must.
struct Lit {
    @builtin(position) position: vec4<f32>,
    @location(0) world: vec4<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) sunlit: vec3<f32>,
    @location(3) sky: vec3<f32>,
    /// The air's own light, and how much of what's behind it comes through.
    @location(4) air: vec4<f32>,
}

/// Where a corner of grass or of a bush goes when the car is there: under it, or beside its doors.
fn gives_way(p: vec3<f32>, root: vec3<f32>, grass: bool) -> vec3<f32> {
    let arm = p - weather.car.xyz;
    if (dot(arm, arm) > 80.0) { return p; }
    let ahead = weather.ahead.xyz;
    let right = normalize(vec3<f32>(-ahead.z, 0.0, ahead.x));
    let along = dot(arm, ahead);
    let aside = dot(arm, right);
    let there = (1.0 - smoothstep(2.15, 2.6, along)) * smoothstep(-2.3 - weather.car.w, -2.1, along);
    let high = arm.y - ahead.y * along;
    if (grass) {
        let under = there * (1.0 - smoothstep(0.85, 1.1, abs(aside)));
        // Just below the ground: lying on it, the blades' wide pictures would show.
        return p - vec3<f32>(0.0, max(high + 0.12, 0.0) * under, 0.0);
    }
    // One that stands in the car's way goes under it, one beside that leans out.
    let stands = dot(root - weather.car.xyz, right);
    let under = 1.0 - smoothstep(0.65, 0.95, abs(stands));
    let side = sign(stands);
    let out = max(1.0 + 0.12 * high - aside * side, 0.0) * (1.0 - smoothstep(1.5, 2.3, high));
    return p + there * mix(right * side * out, vec3<f32>(0.0, -0.9 * max(high - 0.08, 0.0), 0.0), under);
}

@vertex
fn vertex(packed: Vertex) -> Lit {
    var out: Lit;
    let v = decompress_vertex(packed, packed.instance_index);
    let world = mesh_functions::get_world_from_local(packed.instance_index);
    var p = mesh_functions::mesh_position_local_to_world(world, vec4<f32>(v.position, 1.0));
    let grass = leaf.w > 0.5;
    let to_eye = view.world_position - p.xyz;
    let dist = length(to_eye);
    let V = to_eye / dist;
    let t = globals.time;
    let gust = 0.4 + 0.6 * sin(dot(p.xz, vec2<f32>(0.05, 0.03)) - t * 0.8);
    // A storm bends everything over and shakes it.
    let storm = weather.cloud;
    let sway = v.uv_b.x * ((0.16 + 0.34 * storm) * gust + (0.07 + 0.08 * storm) * sin(t * 2.3 + p.x * 0.7 + p.z * 0.9)
        + 0.10 * storm * sin(t * 6.1 + p.x * 1.3 - p.z * 0.8));
    p.x += sway;
    p.z += sway * 0.5;
    // Somebody ran into this one: see shaken.rs. The trunk bends more the higher up.
    let root = world[3].xyz;
    let high = clamp((p.y - root.y) / 6.0, 0.0, 1.6);
    let lean = weather.struck.zw * (high * high * step(distance(root.xz, weather.struck.xy), 0.3));
    p.x += lean.x;
    p.z += lean.y;
    if (leaf.w > 0.1) { p = vec4<f32>(gives_way(p.xyz, world[3].xyz, grass), 1.0); }

    // The tag: sun past the hills, and a shade of its own.
    let tag = mesh_functions::get_tag(packed.instance_index);
    let sun = v.uv_b.y * f32(tag & 255u) / 255.0;
    let tint = v.color.rgb * f32(tag >> 8u) / 100.0;
    let open = v.color.a;
    let wood = v.uv.x < -0.5;
    // Grass has a number of its own in its normal: with distance, fewer and fewer stand.
    var up = v.normal;
    if (grass) { up = vec3<f32>(0.0, 1.0, 0.0); }
    let n = normalize(mesh_functions::mesh_normal_local_to_world(up, packed.instance_index) + vec3<f32>(0.0, 0.0001, 0.0));

    // A crown lets light round and through: wrap it, and add what shines through towards us.
    let nl = dot(n, SUN);
    let front = select(max(nl * 0.7 + 0.3, 0.0), max(nl, 0.0), wood);
    let into = max(dot(-V, SUN), 0.0);
    let through = select(leaf.x * (0.30 + 1.6 * pow(into, 4.0)), 0.0, wood);
    let glow = vec3<f32>(1.12, 1.05, 0.62);
    let air = haze(p.xyz);
    out.sunlit = exposed(tint * sun_light() / PI * sun * (front + through * glow) * (0.35 + 0.65 * open)) * air.a;
    // Leaves catch a lamp whichever way they hang.
    let lit = lamps(p.xyz, V) * 0.75;
    out.sky = exposed(tint * (sky_light(n) * open + lit)) * air.a;
    out.air = vec4<f32>(exposed(air.rgb), air.a);
    out.world = p;
    out.uv = v.uv;
    out.position = position_world_to_clip(p.xyz);
    if (grass && v.normal.x < smoothstep(35.0, 105.0, dist) * 0.72) { out.position = vec4<f32>(0.0, 0.0, -1.0, 1.0); }
    return out;
}

@fragment
fn fragment(in: Lit) -> @location(0) vec4<f32> {
    let at = in.uv * leaf.yz;
    let wide = max(dot(dpdx(at), dpdx(at)), dot(dpdy(at), dpdy(at)));
    let photo_ = textureSample(photo, photo_sampler, in.uv);
    var base = vec3<f32>(1.0);
    var alpha = 1.0;
    // Small pictures lose their thin parts: make up for it, then sharpen the edge for coverage.
    // Outside the `if`: WebGPU only compares neighbouring pixels where all of them pass.
    var a = photo_.a * (1.0 + max(0.5 * log2(max(wide, 1e-6)), 0.0) * select(0.12, 0.03, leaf.w > 0.5));
    // Grass comes out of the ground softly, not from a cut edge.
    if (leaf.w > 0.5) { a *= smoothstep(0.0, 0.22, (0.585 - in.uv.y) / 0.58) * 0.75 + 0.25; }
    let edge = max(fwidth(a), 0.0001);
    if (in.uv.x > -0.5) {
        base = photo_.rgb;
        alpha = clamp((a - 0.42) / edge + 0.5, 0.0, 1.0);
        if (alpha < 0.02) { discard; }
    }
    let sun = sunshine(in.world, vec3<f32>(0.0, 1.0, 0.0), in.position.xy, 1.0);
    // At a triangle's edge a light can come out below zero, and that's a black dot.
    let light = max(in.sunlit, vec3<f32>(0.0)) * sun + max(in.sky, vec3<f32>(0.0));
    // A lamp lights the blades' ends; between their feet it's dark.
    var foot = 1.0;
    if (leaf.w > 0.5) { foot = mix(1.0, 0.22 + 0.78 * smoothstep(0.08, 0.62, (0.585 - in.uv.y) / 0.58), smoothstep(0.3, 0.6, weather.night)); }
    return vec4<f32>(base * light * foot + in.air.rgb, alpha);
}
