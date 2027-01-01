// Water on the asphalt, over what ground.wesl has drawn: it mirrors cars, lamps, trees and lightning.
import bevy_pbr::render::{forward_io::VertexOutput, mesh_view_bindings::view};
import long_detour::look::light::{hash, wet, noise};
import long_detour::look::screen::mirrored;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let lat = in.uv.x;
    let s = in.uv.y;
    let side = abs(lat);
    let soaked = wet();
    let paved = 1.0 - smoothstep(3.55, 3.75, side);
    let to_eye = view.world_position - in.world_position.xyz;
    let dist = length(to_eye);
    let V = to_eye / dist;
    let N = normalize(in.world_normal);
    // How much a flat mirror of water would give back.
    let F = 0.02 + 0.98 * pow(1.0 - max(dot(N, V), 0.0), 5.0);
    if (paved * soaked * F < 0.004) { discard; }
    // Where water stands: in the wheel tracks and in hollows, as in ground.wesl.
    let track = exp(-pow((abs(side - 1.85) - 0.76) / 0.34, 2.0));
    let deep = blotch(vec2<f32>(lat * 0.8, s * 0.11) + 60.0) * 0.75 + blotch(vec2<f32>(lat * 2.3, s * 0.5) + 80.0) * 0.25 + track * 0.12 - 0.05;
    let puddle = smoothstep(0.12, 0.30, max(in.color.b, 0.0) + (blotch(vec2<f32>(lat * 1.7, s * 0.9) + 30.0) - 0.5) * 0.22);
    let pool = max(smoothstep(0.60, 0.72, deep) * 0.7, puddle) * smoothstep(0.35, 0.9, soaked);
    // Between the pools the stones stand out of it.
    // Once they're finer than a pixel they no longer bend the image, they draw it out.
    let pixel = max(length(dpdx(in.uv)), length(dpdy(in.uv)));
    let single = 1.0 - smoothstep(0.008, 0.03, pixel);
    let rough = (1.0 - pool) * 0.03 * single;
    let grain = vec2<f32>(noise(in.uv * 21.0), noise(in.uv * 23.0 + 7.0)) - 0.5;
    let n = normalize(N + vec3<f32>(grain.x, 0.0, grain.y) * rough);
    var R = reflect(-V, n);
    R = normalize(vec3<f32>(R.x, max(R.y, 0.01), R.z));
    let seen = mirrored(in.world_position.xyz + N * 0.02, R, 120.0, hash(in.position.xy), mix(0.55, 0.06, pool));
    let share = clamp(soaked * paved * (0.40 + 0.60 * pool) * F * seen.sure, 0.0, 1.0);
    return vec4<f32>(seen.colour * share, share);
}

/// As the last layer of the ground's photographs, near enough.
fn blotch(p: vec2<f32>) -> f32 { return noise(p); }
