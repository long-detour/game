// Rain on paint: beads that sit still on what faces up, and runs on what's steep, drawn back by the
// wind. Only their shape is made here; the clear coat mirrors the sky in them by itself.
// The idea of splitting it by the way a face looks is from "Dripping Rain", see docs/car.md.
import bevy_pbr::render::mesh_view_bindings::{globals, view, light_probes, environment_map_sampler};
@if(ENVIRONMENT_MAP && MULTIPLE_LIGHT_PROBES_IN_ARRAY) import bevy_pbr::render::mesh_view_bindings::specular_environment_maps;
@if(ENVIRONMENT_MAP && !MULTIPLE_LIGHT_PROBES_IN_ARRAY) import bevy_pbr::render::mesh_view_bindings::specular_environment_map;
import long_detour::look::bent::bent;

/// `lean`: how far the water's surface is tilted, along the two directions of the sheet of metal.
/// `there`: how much water there is, 0 to 1.
struct Bead { lean: vec2<f32>, there: f32 }

fn dice(at: vec2<f32>) -> vec2<f32> {
    let p = fract(at.xyx * vec3<f32>(0.1031, 0.1030, 0.0973));
    let q = p + dot(p, p.yzx + 33.33);
    return fract((q.xx + q.yz) * q.zy);
}

/// A dome: flat on top, steep at its edge.
fn dome(q: vec2<f32>, soft: f32) -> Bead {
    let r = length(q);
    return Bead(q * (0.35 + 0.75 * r * r), 1.0 - smoothstep(1.0 - soft, 1.0, r));
}

/// Beads of at most a third of `each` metres. They dry or are washed away one by one, and others come.
fn still(p: vec2<f32>, each: f32, stays: f32, wet: f32, pixel: f32) -> Bead {
    let cell = floor(p / each);
    let turn = globals.time / stays + dice(cell + 31.0).x;
    let own = dice(cell + 17.0 * (floor(turn) % 64.0) + 3.0);
    let more = dice(cell.yx + 11.0 * (floor(turn) % 64.0) + 9.0);
    if (more.x > 0.25 + 0.7 * wet) { return Bead(vec2<f32>(0.0), 0.0); }
    let age = fract(turn);
    // It grows as more rain falls on it.
    let size = each * (0.12 + 0.21 * own.x) * (0.6 + 0.4 * smoothstep(0.0, 0.5, age)) * (1.0 - smoothstep(0.92, 1.0, age));
    let q = (p / each - cell - 0.35 - 0.3 * vec2<f32>(own.y, more.y)) * each / max(size, 1e-4);
    var one = dome(q, clamp(pixel / max(size, 1e-4), 0.05, 1.0));
    // One that's narrower than two pixels can't be seen as a bead: it would only make the metal look torn.
    one.there *= smoothstep(0.8, 1.4, size / pixel);
    return one;
}

/// Runs down a side, `p.y` upwards, with a thin wet trail over each.
fn runs(p: vec2<f32>, wet: f32, pixel: f32) -> Bead {
    let row = vec2<f32>(0.045, 0.30);
    let lane = floor(p.x / row.x);
    let mine = dice(vec2<f32>(lane, 5.0));
    let y = p.y / row.y + globals.time * (0.02 + 0.07 * mine.x) + mine.y;
    let which = dice(vec2<f32>(lane, floor(y) % 512.0) + 23.0);
    if (which.x > 0.55 * wet) { return Bead(vec2<f32>(0.0), 0.0); }
    let x = (p.x / row.x - lane - 0.3 - 0.4 * which.y - 0.06 * sin(y * 17.0)) * row.x;
    let over = (fract(y) - 0.15) * row.y;
    let wide = mix(0.0045, 0.0018, smoothstep(0.0, 0.03, over));
    let q = vec2<f32>(x, min(over, 0.0) * 0.7) / wide;
    var one = dome(q, clamp(pixel / wide, 0.05, 1.0));
    one.there *= (1.0 - smoothstep(0.05, 0.20, over)) * smoothstep(0.5, 1.0, wide / pixel);
    return one;
}

/// What lies on the metal at `at`, in the car's own frame, where it faces `normal`. The result leans
/// along the car's axes.
fn beads(at: vec3<f32>, normal: vec3<f32>, pixel: f32) -> vec4<f32> {
    let wet = bent.glass.y;
    let away = abs(normal);
    let steep = away.y / max(max(away.x, away.z), 1e-3);
    let up = steep > 0.8;
    // The sheet's own two directions.
    var across = vec3<f32>(1.0, 0.0, 0.0);
    var along = vec3<f32>(0.0, 0.0, 1.0);
    if (!up) {
        along = vec3<f32>(0.0, 1.0, 0.0);
        if (away.x > away.z) { across = vec3<f32>(0.0, 0.0, 1.0); }
    }
    let p = vec2<f32>(dot(at, across), dot(at, along));
    var most = still(p, 0.019, 23.0, wet, pixel);
    let fine = still(p + 0.37, 0.0085, 11.0, wet, pixel);
    if (fine.there > most.there) { most = fine; }
    // A few have run together. Those one still sees from behind the car.
    let large = still(p * vec2<f32>(1.0, 0.8) + 0.71, 0.036, 37.0, wet * 0.7, pixel);
    if (large.there > most.there) { most = large; }
    if (!up) {
        let run = runs(p, wet, pixel);
        if (run.there > most.there) { most = run; }
    }
    // Where the two patterns meet there's neither, or the halves of beads would draw a torn edge.
    let whole = smoothstep(0.02, 0.18, abs(steep - 0.8));
    return vec4<f32>(across * most.lean.x + along * most.lean.y, most.there * whole);
}

/// How much of the sky overhead the bright spot in a drop shows.
const GATHERS: f32 = 0.8;

/// The light of that spot.
@if(ENVIRONMENT_MAP)
fn gathered() -> vec3<f32> {
    let blurred = 0.6 * f32(light_probes.smallest_specular_mip_level_for_view);
    let up = vec3<f32>(0.0, 1.0, 0.0);
    @if(MULTIPLE_LIGHT_PROBES_IN_ARRAY)
    let sky = textureSampleLevel(specular_environment_maps[max(light_probes.view_cubemap_index, 0)], environment_map_sampler, up, blurred).rgb;
    @if(!MULTIPLE_LIGHT_PROBES_IN_ARRAY)
    let sky = textureSampleLevel(specular_environment_map, environment_map_sampler, up, blurred).rgb;
    return sky * GATHERS * light_probes.intensity_for_view * view.exposure;
}
@if(!ENVIRONMENT_MAP)
fn gathered() -> vec3<f32> { return vec3<f32>(0.0); }
