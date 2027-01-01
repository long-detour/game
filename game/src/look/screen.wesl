// What a wet or shining surface mirrors of what's on the screen already. For materials that read the
// finished picture (`reads_view_transmission_texture`): they're drawn after everything else, and get
// a copy of the picture and of its depth. That's from our own Bevy: `ScreenSpaceTransmission::depth`.
import bevy_pbr::render::{mesh_view_bindings::view, view_transformations::{position_world_to_view, direction_world_to_view, position_view_to_clip}};
@if(VIEW_TRANSMISSION_DEPTH) import bevy_pbr::render::mesh_view_bindings::{view_transmission_texture, view_transmission_sampler, view_transmission_depth_texture};

struct Mirrored {
    /// As it's in the picture: `exposed` and `hazed` already.
    colour: vec3<f32>,
    /// 0 if there's nothing on the screen in that direction, up to 1.
    sure: f32,
}

/// How many looks along the way there are at most, and how many then find the exact place.
const LOOKS: i32 = 40;
const CLOSER: i32 = 5;
/// How often the picture is read to draw it out.
const BLURS: i32 = 10;

@if(VIEW_TRANSMISSION_DEPTH)
fn depth_at(uv: vec2<f32>) -> f32 {
    let size = vec2<f32>(textureDimensions(view_transmission_depth_texture));
    return textureLoad(view_transmission_depth_texture, vec2<i32>(clamp(uv, vec2<f32>(0.0), vec2<f32>(0.9999)) * size), 0);
}

/// From `p` in direction `dir`, both in the world, for up to `far` metres. `start`, 0 to 1, is
/// another for each pixel, so that steps don't show as bands. `blur` is how much of the screen's
/// height the picture is drawn out over, as rough asphalt does it.
@if(VIEW_TRANSMISSION_DEPTH)
fn mirrored(p: vec3<f32>, dir: vec3<f32>, far: f32, start: f32, blur: f32) -> Mirrored {
    var out = Mirrored(vec3<f32>(0.0), 0.0);
    let start_at = position_world_to_view(p);
    let way = direction_world_to_view(dir);
    // Not to behind the camera.
    var long = far;
    if (way.z > 0.0) { long = min(far, (-0.15 - start_at.z) / way.z); }
    if (long <= 0.0) { return out; }
    // Even steps on the screen are even steps of 1 / distance, and so is what the depth holds.
    let a = position_view_to_clip(start_at);
    let b = position_view_to_clip(start_at + way * long);
    let first = a.xyz / a.w;
    let last = b.xyz / b.w;
    var span = last - first;
    // Only as far as the screen goes.
    let edge = (sign(span.xy) - first.xy) / select(span.xy, vec2<f32>(1e-6), abs(span.xy) < vec2<f32>(1e-6));
    let ends = clamp(min(edge.x, edge.y), 0.0, 1.0);
    span *= ends;
    let near = view.clip_from_view[3][2];
    var before = 0.0;
    var hit = -1.0;
    for (var i = 0; i < LOOKS; i++) {
        // Closer together at first, where a wheel stands on its own mirror image.
        let k = (f32(i) + start) / f32(LOOKS);
        let t = k * mix(k, 1.0, 0.35);
        let at = first + span * t;
        let there = depth_at(at.xy * vec2<f32>(0.5, -0.5) + 0.5);
        if (there > at.z) {
            // Behind what's drawn there: hit it, or passed far behind it?
            let ray = near / at.z;
            let step_ = ray - near / (first.z + span.z * before);
            if (ray - near / there < 0.4 + 1.5 * abs(step_)) { hit = t; break; }
        }
        before = t;
    }
    if (hit < 0.0) { return out; }
    for (var i = 0; i < CLOSER; i++) {
        let t = 0.5 * (before + hit);
        let at = first + span * t;
        if (depth_at(at.xy * vec2<f32>(0.5, -0.5) + 0.5) > at.z) { hit = t; } else { before = t; }
    }
    let uv = (first.xy + span.xy * hit) * vec2<f32>(0.5, -0.5) + 0.5;
    let spread = vec2<f32>(0.0, blur * hit * length(span.xy));
    for (var i = 0; i < BLURS; i++) {
        let by = (f32(i) + start) / f32(BLURS) - 0.5;
        // Hardly ever, one bright spot would be all there is.
        out.colour += min(textureSampleLevel(view_transmission_texture, view_transmission_sampler, uv + spread * by, 0.0).rgb, vec3<f32>(6.0)) / f32(BLURS);
    }
    // It ends softly where the picture ends.
    let rim = min(uv, 1.0 - uv);
    out.sure = smoothstep(0.0, 0.08, rim.x) * smoothstep(0.0, 0.08, rim.y);
    return out;
}
