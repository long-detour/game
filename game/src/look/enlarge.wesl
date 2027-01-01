// The scene may be drawn smaller than the finished picture, into the top left of its texture. `scene`:
// what part of the width and height that is, and that in pixels.

/// The scene at `uv`. Nothing beside it may come in.
fn as_drawn(picture: texture_2d<f32>, smoothly: sampler, uv: vec2<f32>, scene: vec4<f32>) -> vec3<f32> {
    let half_ = 0.5 / scene.zw;
    return textureSampleLevel(picture, smoothly, clamp(uv, half_, 1.0 - half_) * scene.xy, 0.0).rgb;
}

/// The scene at `uv`, made larger where it's smaller than the picture: by Catmull and Rom's curve through
/// sixteen pixels, which keeps edges where a straight mix would blur them. Five looks do for that, as
/// each falls between pixels (after Jorge Jimenez, "Filmic SMAA"). The corners hardly count.
fn enlarged(picture: texture_2d<f32>, smoothly: sampler, uv: vec2<f32>, scene: vec4<f32>) -> vec3<f32> {
    if (scene.x >= 1.0) { return textureLoad(picture, vec2<i32>(clamp(uv, vec2<f32>(0.0), vec2<f32>(0.9999)) * scene.zw), 0).rgb; }
    let at = uv * scene.zw;
    let middle = floor(at - 0.5) + 0.5;
    let f = at - middle;
    let w0 = f * (-0.5 + f * (1.0 - 0.5 * f));
    let w1 = 1.0 + f * f * (-2.5 + 1.5 * f);
    let w2 = f * (0.5 + f * (2.0 - 1.5 * f));
    let w3 = f * f * (-0.5 + 0.5 * f);
    let w12 = w1 + w2;
    let a = (middle - 1.0) / scene.zw;
    let b = (middle + w2 / w12) / scene.zw;
    let c = (middle + 2.0) / scene.zw;
    let all_ = w12.x * w12.y + (w0.x + w3.x) * w12.y + w12.x * (w0.y + w3.y);
    let sum = as_drawn(picture, smoothly, b, scene) * (w12.x * w12.y)
        + as_drawn(picture, smoothly, vec2<f32>(a.x, b.y), scene) * (w0.x * w12.y)
        + as_drawn(picture, smoothly, vec2<f32>(c.x, b.y), scene) * (w3.x * w12.y)
        + as_drawn(picture, smoothly, vec2<f32>(b.x, a.y), scene) * (w12.x * w0.y)
        + as_drawn(picture, smoothly, vec2<f32>(b.x, c.y), scene) * (w12.x * w3.y);
    return max(sum / all_, vec3<f32>(0.0));
}
