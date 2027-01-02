// Sheet metal up close, where a crash has squeezed it: it breaks into flat pieces with sharp folds
// between them, the paint cracks along the folds, and what it slid along has scratched it down to
// the steel. bent.wesl moves the metal itself; this is what's finer than its triangles. All in the
// car's own frame, metres, and always in the same places.
import long_detour::look::around::blots;

/// `tilt`: how the piece here leans. `bare`: how much of the paint is gone, `primer`: how much of it is
/// only scratched.
struct Torn { tilt: vec3<f32>, bare: f32, primer: f32 }

/// One set of folds: pieces `1 / (2 * length(across))` metres wide. How they lean, 1 or -1 and sharp in
/// between, and how near the fold is, 0 to 1.
fn folds(at: vec3<f32>, across: vec3<f32>, pixel: f32) -> vec2<f32> {
    let many = length(across);
    // Metres from the nearest fold, and on which side.
    let off = (abs(fract(dot(at, across)) - 0.5) - 0.25) / many;
    let soft = max(pixel, 0.004);
    return vec2<f32>(clamp(off / soft, -1.0, 1.0), 1.0 - smoothstep(0.5, 1.5, abs(off) / soft));
}

/// `strain`: how much the metal is squeezed here, 0 to 1.
fn torn(at: vec3<f32>, strain: f32, pixel: f32) -> Torn {
    // No fold is quite straight.
    let bowed = at + 0.07 * (vec3<f32>(blots(at * 3.1), blots(at.zxy * 2.7), blots(at.yzx * 3.5)) - 0.5);
    const ONE: vec3<f32> = vec3<f32>(1.1, 1.9, 3.3);
    const TWO: vec3<f32> = vec3<f32>(-4.3, 2.6, 3.0);
    const SMALL: vec3<f32> = vec3<f32>(5.2, -6.1, 8.3);
    let a = folds(bowed, ONE, pixel);
    let b = folds(bowed, TWO, pixel);
    let c = folds(bowed, SMALL, pixel);
    // The small ones only where it's worst.
    let worst = smoothstep(0.35, 0.9, strain);
    let much = smoothstep(0.04, 0.5, strain);
    var out: Torn;
    out.tilt = (normalize(ONE) * a.x * 0.20 + normalize(TWO) * b.x * 0.16) * much + normalize(SMALL) * c.x * 0.15 * worst;
    let fold = max(max(a.y, b.y) * much, c.y * worst);
    // Long scratches along the car, in patches, and rougher ones where it's worst.
    let patchy = blots(at * 4.7);
    let fine = blots(at * vec3<f32>(95.0, 120.0, 3.0));
    let rough = blots(at * vec3<f32>(34.0, 41.0, 5.0));
    let scratched = smoothstep(0.66, 0.74, fine * 0.55 + rough * 0.25 + strain * patchy * 0.55);
    let chipped = fold * smoothstep(0.38, 0.55, blots(at * 27.0) * 0.6 + strain * 0.5);
    let far = 1.0 - smoothstep(0.006, 0.02, pixel);
    out.bare = clamp(max(chipped, scratched * much) * mix(0.35, 1.0, far), 0.0, 1.0);
    out.primer = clamp(smoothstep(0.58, 0.68, fine * 0.35 + rough * 0.35 + strain * patchy * 0.55) * much, 0.0, 1.0);
    return out;
}
