// What a lens adds to what goes through it.

/// What the lens makes of the sun: a wide thin streak, and its own glasses mirrored on a line
/// through the middle. `sun`: where it is, 0 to 1 from the top left, and how bright; `across`: width / height.
fn flare(uv: vec2<f32>, sun: vec3<f32>, across: f32) -> vec3<f32> {
    if (sun.z <= 0.0) { return vec3<f32>(0.0); }
    let wide = vec2<f32>(across, 1.0);
    let to = (uv - sun.xy) * wide;
    var sum = vec3<f32>(1.0, 0.62, 0.35) * 0.35 * exp(-abs(to.y) * 160.0 - abs(to.x) * 2.2);
    let line = (0.5 - sun.xy) * wide;
    for (var i = 0; i < 5; i++) {
        let k = vec4<f32>(0.55, 0.9, 1.35, 1.7)[i % 4] + 0.5 * f32(i / 4);
        let size = vec4<f32>(0.02, 0.045, 0.03, 0.09)[i % 4];
        let r = length(to - line * k) / size;
        let tint = mix(vec3<f32>(1.0, 0.55, 0.25), vec3<f32>(0.35, 0.65, 1.0), f32(i) / 4.0);
        sum += tint * 0.05 * (1.0 - smoothstep(0.75, 1.0, r)) * (0.5 + 0.5 * r * r);
    }
    return sum * sun.z;
}
