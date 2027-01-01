// The race track: its asphalt, paint, kerbs and gravel. ground.wesl does the rest with them, the water above all.
// The widths and where bends have kerbs and gravel are those in crates/road/src/lap.rs, or cars would drive on
// something else than one sees.
import long_detour::look::skins::{ASPHALT, WORN, Skin, skin, blend, noise};
import long_detour::look::light::hash;

/// Half the asphalt's width, how it bends there (1/m, to the right), and metres right of the middle.
struct Track { half: f32, bend: f32, lat: f32 }

fn kerb(t: Track) -> f32 { return 1.3 * smoothstep(0.0022, 0.0042, abs(t.bend)); }

/// Past the asphalt, metres.
fn past(t: Track) -> f32 { return abs(t.lat) - t.half; }

fn paved_to(t: Track, crumble: f32) -> f32 {
    return 1.0 - smoothstep(-0.03, 0.03, past(t) - kerb(t) - crumble * 0.25 * step(kerb(t), 0.01));
}

fn gravel_bed(t: Track, small: f32, medium: f32) -> f32 {
    // The outside of a bend to the right is on the left.
    let much = smoothstep(0.0045, 0.0085, -t.bend * sign(t.lat));
    let ragged = (small - 0.5) * 0.7 + (medium - 0.5) * 0.8;
    let out = past(t) + ragged;
    return smoothstep(0.35, 0.65, much + (medium - 0.5) * 0.2) * smoothstep(5.8, 6.3, out) * (1.0 - smoothstep(23.5, 24.5, out));
}

/// Short, even and green, with the broad bands a mower leaves.
fn mown(c: vec3<f32>, p: vec2<f32>, medium: f32, dist: f32) -> vec3<f32> {
    let band = smoothstep(0.35, 0.65, noise(vec2<f32>(p.x * 0.33 + p.y * 0.05, p.y * 0.02) + 3.0));
    return mix(c, vec3<f32>(0.040, 0.066, 0.016) * (0.55 + 0.9 * medium), 0.55) * mix(0.88, 1.12, band);
}

/// How near the water is to standing on it, 0 to 1: wide, flat hollows, drawn out along the track.
fn standing(t: Track, s: f32) -> f32 {
    let wide = noise(vec2<f32>(t.lat * 0.17 + 11.0, s * 0.040)) * 0.62 + noise(vec2<f32>(t.lat * 0.47, s * 0.13) + 40.0) * 0.26;
    return wide + noise(vec2<f32>(t.lat * 1.9, s * 0.8) + 20.0) * 0.12 - 0.06 * smoothstep(0.0, 1.0, past(t) + 1.0);
}

/// A band from -`half` to `half`, soft by a pixel.
fn line(off: f32, half: f32, soft: f32) -> f32 {
    return 1.0 - smoothstep(half - soft, half + soft, abs(off));
}

fn race_track(t: Track, uv: vec2<f32>, rx: vec2<f32>, ry: vec2<f32>, fine: vec2<f32>) -> Skin {
    let s = uv.y;
    var a = skin(ASPHALT, uv, rx, ry, 0.80);
    let old = skin(WORN, uv + vec2<f32>(0.4, 0.0), rx, ry, 0.55);
    // Laid in three strips, each a little older than the next, with a seam between them.
    let strip = floor((t.lat / t.half + 1.0) * 1.5);
    let age = noise(vec2<f32>(strip * 7.3, s * 0.011)) * 0.6 + noise(vec2<f32>(t.lat * 0.5, s * 0.05)) * 0.4;
    a = blend(a, old, smoothstep(0.45, 0.7, age) * 0.5);
    a.c = mix(vec3<f32>(dot(a.c, vec3<f32>(0.3333))), a.c, 0.5) * vec3<f32>(0.60, 0.62, 0.66) * mix(0.88, 1.10, age);
    a.n *= 0.6;
    let soft = fine.x * 0.7 + 0.004;
    let seam = line(abs(t.lat) - t.half / 3.0, 0.012, soft) * clamp(0.03 / max(fine.x, 0.01), 0.0, 1.0);
    a.c *= 1.0 - 0.5 * seam;
    // Rubber where everybody drives: across to the inside of each bend.
    let ideal = clamp(t.bend * 90.0, -1.0, 1.0) * (t.half - 2.2);
    a.c *= 1.0 - 0.22 * exp(-pow((t.lat - ideal) / 2.0, 2.0));

    // White edges, worn where the stones stand up.
    let worn = smoothstep(0.25, 0.60, noise(vec2<f32>(t.lat * 9.0, s * 2.3)) * 0.5 + noise(vec2<f32>(t.lat * 31.0, s * 27.0)) * 0.3 + a.h * 0.3);
    var paint = line(past(t) + 0.11, 0.065, soft) * mix(0.95, worn, 0.5);
    var colour = vec3<f32>(0.62, 0.61, 0.58);
    // The start line: two rows of squares.
    if (s > 0.0 && s < 1.6) {
        let square = floor(vec2<f32>(t.lat, s) / 0.8);
        let white = abs(fract((square.x + square.y) * 0.5) * 2.0);
        paint = mix(0.95, worn, 0.3);
        colour = mix(vec3<f32>(0.015), vec3<f32>(0.66), step(0.5, white));
    }
    a.c = mix(a.c, colour, paint);
    a.r = mix(a.r, 0.5, paint);

    // Kerbs: red and white by turns, sooty from tyres.
    let on = smoothstep(-soft, soft, past(t));
    if (on > 0.0) {
        let block = s / 2.4;
        let red = smoothstep(-fine.y, fine.y, abs(fract(block) - 0.5) * 2.4 - 0.6);
        let soot = noise(vec2<f32>(t.lat * 1.3, s * 0.22)) * 0.6 + noise(vec2<f32>(t.lat * 6.0, s * 1.7)) * 0.4;
        var k = a;
        k.c = mix(vec3<f32>(0.50, 0.49, 0.47), vec3<f32>(0.33, 0.022, 0.020), red) * mix(0.45, 1.05, smoothstep(0.2, 0.7, soot));
        k.r = 0.55;
        k.h = 0.8;
        k.n *= 0.5;
        a = blend(a, k, on);
    }
    return a;
}
