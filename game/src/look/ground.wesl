// The road and the land. uv: metres right of the road's middle (99 where there's no road), metres along.
// colour: sun past the hills, sun past the woods, how wooded (below 0 for a lay-by's gravel; on the asphalt, how deep a puddle), height over the water / 10.
import bevy_pbr::render::{forward_io::VertexOutput, mesh_view_bindings::{view, globals}};
import long_detour::look::light::{SUN, sun_light, shadows_end, PI, exposed, horizon, sky_light, soft_sunshine, hazed, hash, wet, cloud, weather, lamps};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var colours: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var colours_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var bumps: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var bumps_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var mirror: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(5) var blotches: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(6) var blotches_sampler: sampler;

const ASPHALT: i32 = 0;
const WORN: i32 = 1;
const GRASS: i32 = 2;
const GRAVEL: i32 = 3;
const ROCK: i32 = 4;
const LITTER: i32 = 5;

/// Soft noise, one blotch per unit: `photo::blotches`, a pixel to each, and eased from one to the next.
fn noise(p: vec2<f32>) -> f32 {
    let q = p - 0.0625;
    let f = fract(q);
    return textureSampleLevel(blotches, blotches_sampler, (floor(q) + f * f * (3.0 - 2.0 * f) + 0.5) / 64.0, 0.0).r;
}

struct Skin { c: vec3<f32>, h: f32, n: vec2<f32>, r: f32 }

fn skin(layer: i32, uv: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, k: f32) -> Skin {
    let c = textureSampleGrad(colours, colours_sampler, uv * k, layer, dx * k, dy * k);
    let b = textureSampleGrad(bumps, bumps_sampler, uv * k, layer, dx * k, dy * k);
    return Skin(c.rgb, c.a, b.xy * 2.0 - 1.0, b.z);
}

fn blend(a: Skin, b: Skin, t: f32) -> Skin {
    return Skin(mix(a.c, b.c, t), mix(a.h, b.h, t), mix(a.n, b.n, t), mix(a.r, b.r, t));
}

/// `t` pushed towards 0 or 1 by which of the two stands higher, so gravel lies between grass.
fn raised(t: f32, a: f32, b: f32) -> f32 {
    return smoothstep(0.32, 0.68, t + (b - a) * 0.45 * (1.0 - abs(t * 2.0 - 1.0)));
}

/// Three at once, for little more than one `hash`.
fn hashes(p: vec2<f32>) -> vec3<f32> {
    var q = fract(vec3<f32>(p.xyx) * vec3<f32>(0.1031, 0.1030, 0.0973));
    q += dot(q, q.yxz + 33.33);
    return fract((q.xxy + q.yzz) * q.zyx);
}

/// How the water slopes where drops fall into it: rings that run out and die, each in a square of
/// its own and a new one every second or so. `many`: in how many of the squares one falls.
fn rings(p: vec2<f32>, many: f32) -> vec2<f32> {
    var sum = vec2<f32>(0.0);
    let q = p * 3.2;
    let home = floor(q);
    for (var i = 0; i < 9; i++) {
        let cell = home + vec2<f32>(f32(i % 3) - 1.0, f32(i / 3) - 1.0);
        let time = globals.time * 0.9 + hash(cell + 17.0);
        let turn = floor(time);
        let dice = hashes(cell + turn * 7.3);
        if (dice.z > many) { continue; }
        let age = time - turn;
        let away = q - cell - dice.xy;
        let far = length(away);
        let behind = far - age * 1.25;
        // Off the ring there's nothing to see of it.
        if (abs(behind) > 0.25) { continue; }
        sum += away / max(far, 0.02) * sin(behind * 44.0) * exp(-behind * behind * 90.0) * (1.0 - age) * (1.0 - age);
    }
    return sum;
}

/// What the road at `p` mirrors towards `V`, in the picture's units, and how sure that is. Rough or
/// far off, it's drawn out up and down, as a wet road does it.
fn mirrored(p: vec3<f32>, V: vec3<f32>, n: vec3<f32>, r: f32, dist: f32, frag: vec2<f32>) -> vec4<f32> {
    let m = weather.mirror;
    let up = vec3<f32>(m.z, sqrt(max(1.0 - m.z * m.z - m.w * m.w, 0.0)), m.w);
    let along = normalize(vec3<f32>(-V.x, 0.0, -V.z));
    let far = clamp(dist * 0.9, 4.0, 45.0);
    let wide = 0.012 + 0.16 * r * r + 0.02 * smoothstep(6.0, 60.0, dist);
    let shift = fract(52.9829189 * fract(dot(frag, vec2<f32>(0.06711056, 0.00583715))));
    var sum = vec4<f32>(0.0);
    for (var i = 0; i < 6; i++) {
        let f = (f32(i) + shift) / 6.0 * 2.0 - 1.0;
        var R = reflect(-V, normalize(n + along * f * abs(f) * wide));
        R += up * (abs(dot(R, up)) + 0.004 - dot(R, up));
        // The point it looks at, and where that one's image lies.
        let at = p + R * far;
        let image = at - up * 2.0 * (dot(at, up) - m.x);
        let clip = view.clip_from_world * vec4<f32>(image, 1.0);
        let uv = clip.xy / clip.w * vec2<f32>(0.5, -0.5) + 0.5;
        let one = textureSampleLevel(mirror, bumps_sampler, clamp(uv, vec2<f32>(0.002), vec2<f32>(0.998)), 0.0);
        sum += vec4<f32>(one.rgb * min(1.0, 6.0 / max(max(one.r, max(one.g, one.b)), 0.001)), one.a);
    }
    return sum / 6.0;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let lat = in.uv.x;
    let s = in.uv.y;
    let p = in.world_position.xz;
    let to_eye = view.world_position - in.world_position.xyz;
    let dist = length(to_eye);
    let V = to_eye / dist;
    let N = normalize(in.world_normal);
    let side = abs(lat);

    let road_uv = vec2<f32>(lat, s);
    let rx = dpdx(road_uv);
    let ry = dpdy(road_uv);
    let px = dpdx(p);
    let py = dpdy(p);
    // `fwidth` of both, here because WebGPU doesn't allow it inside an `if`.
    let fine = abs(rx) + abs(ry);

    let broad = noise(p * 0.021);
    let medium = noise(p * 0.11 + 7.0);
    let small = noise(p * 0.63 + 3.0);

    // How far the asphalt reaches: a crumbled edge.
    let crumble = (noise(vec2<f32>(s * 1.7, sign(lat) * 9.0)) - 0.5) * 0.20 + (noise(vec2<f32>(s * 7.0, lat * 7.0)) - 0.5) * 0.07;
    let paved = 1.0 - smoothstep(-0.035, 0.035, side - 3.72 - crumble);

    var k: Skin;
    var grassy = 0.0;
    var F0 = 0.04;

    if (paved < 1.0) {
        let wooded = max(in.color.b, 0.0);
        let dry = skin(GRASS, p, px, py, 0.40);
        var land = dry;
        // A second, wider print of the same grass breaks up the repeats.
        if (dist > 12.0) { land = blend(land, skin(GRASS, p.yx + 3.7, px.yx, py.yx, 0.13), 0.45 * smoothstep(12.0, 40.0, dist)); }
        let green = clamp(smoothstep(0.42, 0.75, broad * 0.6 + medium * 0.4) * 0.55 + smoothstep(9.0, 5.5, side) * 0.25, 0.0, 1.0);
        land.c = mix(land.c, land.c * vec3<f32>(0.60, 0.80, 0.52), green);
        land.c *= 0.72 + 0.5 * medium + 0.18 * (small - 0.5);
        // Where no tufts are drawn, their shade and streaks still show: duller, darker, uneven.
        let beyond = smoothstep(14.0, 27.0, side);
        // Each fades to its middle before it's finer than the pixels.
        let tufts = 0.5 + (noise(p * 1.4 + 11.0) - 0.5) * 0.7 * exp(-dist * 0.018) + (noise(p * 3.1 + 5.0) - 0.5) * 0.5 * exp(-dist * 0.05);
        // Among the tufts lies last year's grass, their own colour.
        land.c *= mix(vec3<f32>(1.0), vec3<f32>(1.24, 1.07, 0.80), smoothstep(5.5, 8.0, side) * (1.0 - 0.5 * beyond));
        land.c *= mix(vec3<f32>(1.0), vec3<f32>(0.80, 0.84, 0.86) * (0.52 + 0.75 * tufts), beyond);
        grassy = 1.0;
        // Rain makes it green again.
        land.c *= mix(vec3<f32>(1.0), vec3<f32>(0.60, 0.92, 0.55), wet());
        // Each photograph is read only where it shows.
        let leafy = clamp(wooded * 1.5 - 0.15 + (medium - 0.5) * 0.7, 0.0, 1.0);
        if (leafy > 0.0) {
            var litter = skin(LITTER, p, px, py, 0.37);
            // Thicker moss here and there.
            let mossy = smoothstep(0.42, 0.66, small * 0.55 + broad * 0.45 + (litter.h - 0.5) * 0.25);
            litter.c = mix(litter.c, vec3<f32>(0.072, 0.118, 0.026) * (0.4 + 2.0 * dot(litter.c, vec3<f32>(3.0))), mossy * 0.6);
            let under = raised(leafy, land.h, litter.h);
            land = blend(land, litter, under);
            grassy *= 1.0 - under * 0.6;
        }
        let steep = smoothstep(0.80, 0.66, N.y + (small - 0.5) * 0.16);
        if (steep > 0.0) {
            land = blend(land, skin(ROCK, p, px, py, 0.16), steep);
            grassy *= 1.0 - steep;
        }
        // Bare, damp earth down at the water.
        let shore = smoothstep(0.10, 0.02, in.color.a + (medium - 0.5) * 0.05);
        let ragged = (small - 0.5) * 2.1 + (medium - 0.5) * 1.5;
        let beside = max(1.0 - smoothstep(mix(4.5, 3.9, wet()), mix(6.1, 5.4, wet()), side + ragged), smoothstep(0.25, 0.75, -in.color.b + (small - 0.5) * 0.4));
        // Wheels throw stones out into the grass next to the gravel and press it down, here more, there
        // less: bare earth and stones in patches, and what grows between them is part dry, part green.
        let trampled = (1.0 - smoothstep(5.6, 8.2, side + (medium - 0.5) * 2.0)) * step(-0.5, in.color.b);
        var strewn = 0.0;
        if (trampled > 0.0) {
            let spots = noise(p * 4.3 + 17.0) * 0.55 + noise(p * 11.0 + 29.0) * 0.45;
            strewn = trampled * smoothstep(0.46, 0.72, spots) * 0.55;
            let straw = smoothstep(0.35, 0.65, noise(p * 1.3 + 41.0) * 0.7 + land.h * 0.3);
            land.c *= mix(vec3<f32>(1.0), mix(vec3<f32>(0.66, 0.74, 0.62), vec3<f32>(1.16, 0.96, 0.76), straw), trampled);
        }
        // A drive: two bare tracks where the wheels go, and short, trodden grass between them.
        // Only the slabs with a drive know of it: metres to the right of its middle, and past its end.
        var drive = vec2<f32>(99.0);
        @if(VERTEX_UVS_B) { drive = in.uv_b; }
        let off = abs(drive.x);
        var tracks = 0.0;
        if (off < 3.0) {
            let fades = 1.0 - smoothstep(0.0, 1.6, drive.y + ragged);
            tracks = (1.0 - smoothstep(0.16, 0.50, abs(off - 0.76) + (small - 0.5) * 0.28 + (medium - 0.5) * 0.25)) * fades;
            let trodden = (1.0 - smoothstep(0.9, 2.1, off + ragged * 0.3)) * fades;
            land.c = mix(land.c, land.c * vec3<f32>(0.84, 0.80, 0.66), trodden);
            // Loose stones have rolled in among the grass.
            // At the road, where everybody turns, nothing grows at all.
            let turning = 1.0 - smoothstep(6.5, 11.0, side + ragged);
            tracks = max(tracks, trodden * mix(0.24, 0.9, turning));
        }
        k = land;
        if (shore + beside + tracks + strewn > 0.0) {
        let stony = lat > 8.9;
        var stones = skin(GRAVEL, select(road_uv, p, stony), select(rx, px, stony), select(ry, py, stony), 0.5);
        stones.c *= vec3<f32>(0.80, 0.76, 0.70);
        land = blend(land, stones, shore);
        land.c *= 1.0 - 0.45 * shore;
        grassy *= 1.0 - shore;

        // The shoulder, with grass growing in from outside.
        let shoulder = raised(max(max(beside, tracks), strewn), land.h, stones.h);
        stones.c *= 0.85 + 0.3 * medium;
        // Pressed into the earth, and damp in the middle of each track.
        stones.c *= 1.0 - 0.22 * tracks * (1.0 - beside);
        k = blend(land, stones, shoulder);
        grassy *= 1.0 - shoulder;
        }
    }

    if (paved > 0.0) {
        let lane = abs(side - 1.85);
        let track = exp(-pow((lane - 0.76) / 0.30, 2.0));
        let age = noise(vec2<f32>(lat * 0.35 + 5.0, s * 0.045)) * 0.65 + noise(vec2<f32>(lat * 1.1, s * 0.21)) * 0.35;
        let aged = smoothstep(0.40, 0.62, age);
        let block = floor(s / 41.0);
        let chance = hash(vec2<f32>(block, 3.0));
        // Each photograph is read only where it shows. Mended squares are made of the new one.
        var new_: Skin;
        var old: Skin;
        if (aged < 1.0 || chance > 0.55) { new_ = skin(ASPHALT, road_uv, rx, ry, 0.52); }
        if (aged > 0.0) { old = skin(WORN, road_uv + vec2<f32>(0.4, 0.0), rx, ry, 0.36); }
        var a = blend(new_, old, aged);
        a.c *= (0.80 + 0.45 * noise(vec2<f32>(lat * 0.8, s * 0.09 + 40.0))) * mix(1.0, 0.84, track);
        a.c *= 1.0 - 0.16 * exp(-pow(lane / 0.38, 2.0));
        a.r = mix(a.r, a.r * 0.80, track);

        // Mended squares, newer and darker.
        if (chance > 0.55) {
            let from_ = (block + 0.15 + 0.4 * hash(vec2<f32>(block, 5.0))) * 41.0;
            let long_ = 3.0 + 11.0 * hash(vec2<f32>(block, 7.0));
            let mid = select(-1.85, 1.85, hash(vec2<f32>(block, 9.0)) > 0.5);
            let wob = (small - 0.5) * 0.05;
            let inside = min(min(s - from_, from_ + long_ - s), 1.45 - abs(lat - mid)) + wob;
            let patch_ = smoothstep(0.0, 0.03, inside);
            a.c = mix(a.c, new_.c * 0.62, patch_);
            a.r = mix(a.r, 0.74, patch_);
            // Its sealed edge.
            let seal = smoothstep(0.06, 0.02, abs(inside));
            a.c = mix(a.c, vec3<f32>(0.022), seal * 0.85);
            a.r = mix(a.r, 0.68, seal);
        }
        // Cracks across, some filled with tar.
        let cell = floor(s / 6.3);
        let where_ = (cell + 0.3 + 0.4 * hash(vec2<f32>(cell, 11.0))) * 6.3
            + (noise(vec2<f32>(lat * 0.9, cell * 3.0)) - 0.5) * 1.1 + (noise(vec2<f32>(lat * 4.3, cell * 5.0)) - 0.5) * 0.22;
        let gap = abs(s - where_);
        let some = hash(vec2<f32>(cell, 13.0));
        let reach = step(0.42, some) * smoothstep(0.0, 0.3, noise(vec2<f32>(lat * 0.5 + cell, 2.0)) - 0.22);
        let tarred = step(0.72, some);
        let wide_ = mix(0.010, 0.042, tarred) + fine.y * 0.4;
        let crack = smoothstep(wide_, wide_ * 0.55, gap) * reach * clamp(0.05 / max(fine.y, 0.02), 0.0, 1.0);
        a.c = mix(a.c, vec3<f32>(0.020), crack * 0.85);
        a.r = mix(a.r, mix(0.95, 0.36, tarred), crack);

        // Paint: a broken yellow line, white edges, worn where the stones stand up.
        let soft = fine.x * 0.7 + 0.006;
        let dash = smoothstep(-0.03, 0.03, 1.5 - abs(fract(s / 8.0) * 8.0 - 4.0));
        let middle = (1.0 - smoothstep(0.055 - soft, 0.055 + soft, abs(lat))) * dash;
        let edges = 1.0 - smoothstep(0.055 - soft, 0.055 + soft, abs(side - 3.38));
        let worn = smoothstep(0.30, 0.52, noise(vec2<f32>(lat * 9.0, s * 2.3)) * 0.45 + noise(vec2<f32>(lat * 31.0, s * 27.0)) * 0.30 + a.h * 0.35);
        let paint = max(middle, edges) * mix(0.92, worn, 0.75);
        a.c = mix(a.c, mix(vec3<f32>(0.62, 0.60, 0.56), vec3<f32>(0.62, 0.40, 0.09), middle), paint);
        a.r = mix(a.r, 0.62, paint);
        // Grit blown in from the shoulder.
        let grit = smoothstep(3.0, 3.7, side) * smoothstep(0.45, 0.8, noise(vec2<f32>(lat * 2.0, s * 0.7))) * 0.5;
        a.c = mix(a.c, vec3<f32>(0.24, 0.20, 0.15), grit);

        if (paved < 1.0) { k = blend(k, a, paved); } else { k = a; }
        grassy *= 1.0 - paved;
    }

    // Wet: darker, and shining where water stands, in the wheel tracks and in hollows.
    let soaked = wet();
    var pool = 0.0;
    var ripple = vec2<f32>(0.0);
    var sheet = 0.0;
    if (soaked > 0.0) {
        let track = exp(-pow((abs(side - 1.85) - 0.76) / 0.34, 2.0));
        // How deep water stands, in parts of the stones' height: it gathers in the wheel tracks, at the
        // road's edge and in hollows, and the highest stones stick out of it.
        let hollows = noise(vec2<f32>(lat * 0.8, s * 0.16) + 60.0) * 0.6 + noise(vec2<f32>(lat * 1.9, s * 0.55) + 80.0) * 0.3 + noise(vec2<f32>(lat * 6.0, s * 3.0) + 20.0) * 0.1;
        let low = track * 0.10 + 0.10 * smoothstep(3.0, 3.7, side);
        let puddle = max(in.color.b, 0.0) * paved + (noise(vec2<f32>(lat * 1.7, s * 0.9) + 30.0) - 0.5) * 0.12;
        let deep = max(hollows + low - 0.56, (puddle - 0.16) * 0.8) * 5.0 - k.h * 0.55 + (soaked - 1.0);
        pool = smoothstep(0.0, 0.22, deep) * mix(smoothstep(0.55, 0.75, hollows) * 0.6, 1.0, paved);
        // Round each puddle the stones are soaked, further away only damp.
        let damp = smoothstep(-0.9, 0.0, deep);
        k.c *= mix(1.0, mix(0.80, mix(0.66, 0.48, damp), paved), soaked) * (1.0 - 0.35 * pool);
        k.r = mix(k.r, mix(k.r * 0.85, mix(k.r * 0.62, 0.30, damp), paved), soaked);
        k.r = mix(k.r, 0.04, pool);
        k.n *= 1.0 - 0.97 * pool;
        // Between the puddles a film of water runs over the whole road. It fills what lies between the
        // stones and only the tallest stand out of it, so the road shines everywhere, not evenly.
        sheet = paved * smoothstep(0.55, 1.0, soaked) * (1.0 - pool) * smoothstep(1.15, 0.65, k.h + (medium - 0.5) * 0.3);
        k.r = mix(k.r, 0.13, sheet * 0.97);
        k.n *= 1.0 - 0.8 * sheet;
        k.c *= 1.0 - 0.3 * sheet;
        // Rings, until they're too far off to see.
        let close = 1.0 - smoothstep(9.0, 30.0, dist);
        let water = max(pool, sheet);
        if (close * water > 0.0) { ripple = rings(p, mix(0.25, 0.9, cloud())) * close * water * 0.10; }
        // The film is uneven, a few centimetres from crest to crest, as it runs off.
        if (close * sheet > 0.0) {
            let w = p * 15.0;
            let here = noise(w) + 0.5 * noise(w * 2.3 + 9.0);
            let east = noise(w + vec2<f32>(0.35, 0.0)) + 0.5 * noise((w + vec2<f32>(0.35, 0.0)) * 2.3 + 9.0);
            let south = noise(w + vec2<f32>(0.0, 0.35)) + 0.5 * noise((w + vec2<f32>(0.0, 0.35)) * 2.3 + 9.0);
            ripple += vec2<f32>(here - east, here - south) * sheet * close * 0.16;
        }
    }

    // Bumps fade before they'd shimmer.
    let bumpy = 1.0 / (1.0 + dist * 0.035);
    let n = normalize(N + (vec3<f32>(k.n.x, 0.0, -k.n.y)) * mix(0.85, 0.6, paved) * bumpy + vec3<f32>(ripple.x, 0.0, ripple.y));
    let nl = max(dot(n, SUN), 0.0);
    let nv = max(dot(n, V), 0.02);

    // Off the road, shadows of twigs get finer than a pixel and break into dots: stop them sooner.
    let end = shadows_end();
    let shaded_to = mix(end, end * 0.4, smoothstep(6.0, 16.0, side));
    let sun = in.color.r * soft_sunshine(in.world_position, N, in.position.xy, in.color.g, shaded_to);
    let hollow = mix(1.0, 0.55 + 0.45 * smoothstep(0.1, 0.6, k.h), 0.7 * bumpy);
    let shade = 1.0 - 0.45 * max(in.color.b, 0.0) * (1.0 - paved);

    // Grass stands up: low sun lights its blades from the side, and shines through them.
    let through = pow(max(dot(-V, SUN), 0.0), 3.0);
    let blades = mix(nl, 0.40 + 0.85 * through, 0.62);
    let lit = mix(nl, blades, grassy);
    // Asphalt and its paint send a lamp's light back to where it came from, more than earth does.
    var c = k.c * (sun_light() * sun * lit / PI + sky_light(n) * hollow * shade + lamps(in.world_position.xyz, n) * (1.0 + 1.4 * paved));

    // Shine: strongest looking along the road into the sun.
    let H = normalize(V + SUN);
    let nh = max(dot(n, H), 0.0);
    let alpha = max(k.r * k.r, 0.03);
    let a2 = alpha * alpha;
    let q = nh * nh * (a2 - 1.0) + 1.0;
    let D = a2 / (PI * q * q);
    let vis = 0.5 / (nl * sqrt(nv * nv * (1.0 - a2) + a2) + nv * sqrt(nl * nl * (1.0 - a2) + a2) + 0.02);
    let F = F0 + (1.0 - F0) * pow(1.0 - max(dot(V, H), 0.0), 5.0);
    let hard = 1.0 - grassy * 0.85;
    c += sun_light() * sun * nl * min(D * vis * F, 6.0) * hard;
    let R = reflect(-V, n);
    let gloss = (1.0 - k.r) * (1.0 - k.r);
    let Fe = F0 + (max(1.0 - k.r, F0) - F0) * pow(1.0 - nv, 5.0);
    // Water mirrors more than stone, most of all far ahead.
    let film = soaked * max(paved, pool);
    var shown = vec3<f32>(0.0);
    if (film > 0.0) {
        let flat_ = normalize(mix(N, n, 0.35 + 0.65 * max(pool, 0.4 * sheet)));
        // Seen from above, water mirrors a fiftieth. The film gets more than that: so a road looks wet
        // behind the car, too, and not only towards the sun.
        let least = mix(0.02, 0.10, sheet);
        let strong = film * pow(1.0 - k.r, 3.0) * (least + (1.0 - least) * pow(1.0 - max(dot(flat_, V), 0.0), 5.0));
        var stands = vec4<f32>(0.0);
        if (weather.mirror.y >= 2.0) {
            // It comes up softly: `faint` in mirror.rs.
            let up = smoothstep(0.0, 1.0, 1.0 - fract(weather.mirror.y) / 0.99);
            // A rippled film blurs what it mirrors, or the ripples would tear it to scraps.
            stands = mirrored(in.world_position.xyz, V, flat_, max(k.r, 0.55 * sheet), dist, in.position.xy) * up;
        }
        // Right behind the car there'd be only the car to mirror, and the road would be a black hole. Yet
        // where a ripple or a ring tilts the water, it mirrors the low sky up ahead past the car. Flat
        // water mustn't: lit all over, the road looks like wet sand.
        // And only there: beside the car the road mirrors trees and sky, and they're better than any wave.
        let arm = in.world_position.xyz - weather.car.xyz;
        let ahead = weather.ahead.xyz;
        let along = dot(arm, ahead);
        let aside = abs(dot(arm, normalize(vec3<f32>(-ahead.z, 0.0, ahead.x))));
        let behind = smoothstep(-9.0, -5.0, along) * (1.0 - smoothstep(-2.0, -1.0, along))
            * (1.0 - smoothstep(0.7, 1.05, aside)) * smoothstep(0.7, 0.95, dot(-V, ahead));
        let skin = max(sheet, pool) * behind;
        stands *= 1.0 - 0.15 * skin;
        if (skin > 0.0) {
            let up_ahead = normalize(vec3<f32>(-V.x, 0.1 * length(V.xz), -V.z));
            // Waves of a centimetre or two, finer than those one sees from further off.
            let w = p * 55.0;
            let here = noise(w);
            let small = vec2<f32>(here - noise(w + vec2<f32>(0.4, 0.0)), here - noise(w + vec2<f32>(0.0, 0.4))) * 0.30;
            let waves = ripple * 0.8 + small * max(sheet, 0.35 * pool);
            let turned = reflect(-V, normalize(N + vec3<f32>(waves.x, 0.0, waves.y)));
            c += horizon(turned) * strong * skin * 3.0 * pow(max(dot(turned, up_ahead), 0.0), 40.0);
        }
        c += horizon(reflect(-V, flat_)) * strong * (1.0 - min(stands.a, 1.0));
        // Dark water under it takes some of the red away.
        shown = max(stands.rgb, vec3<f32>(0.0)) * strong * mix(vec3<f32>(1.0), vec3<f32>(0.74, 0.80, 0.86), pool);
    }
    c += horizon(normalize(vec3<f32>(R.x, max(R.y, 0.02), R.z))) * Fe * hard * (0.35 + 0.65 * sun) * (0.6 + gloss) * (1.0 - film);

    return vec4<f32>(exposed(hazed(c, in.world_position.xyz)) + shown, 1.0);
}
