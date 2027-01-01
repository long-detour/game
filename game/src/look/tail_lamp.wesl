// The glass of your car's tail lamps: three bars on each side, ribbed, with bulbs behind them.

/// The same for the Iron Howl's: a tall one at each end of its wings, with two bulbs above each other.
fn behind_tall_glass(at: vec3<f32>, pixel: f32) -> vec2<f32> {
    const RIB: f32 = 0.012;
    let high = at.y - 0.445;
    let off = (abs(high) - 0.042) / 0.036;
    let sharp = 1.0 - smoothstep(0.25, 0.5, pixel / RIB);
    let turn = at.y / RIB * 6.28319;
    return vec2<f32>((0.9 + 2.6 * exp(-off * off)) * (1.0 + 0.3 * sharp * cos(turn)), 0.0);
}

/// How brightly the glass glows here, 1 on average or so, and how far its ribs lean, to the right.
fn behind_glass(at: vec3<f32>, pixel: f32) -> vec2<f32> {
    const LOWEST: f32 = 0.537;
    const APART: f32 = 0.0592;
    const HALF: f32 = 0.0225;
    const BULBS: f32 = 0.13;
    const RIB: f32 = 0.0085;
    let side = abs(at.x);
    // The side markers are of the same glass, and have one small bulb.
    if (side > 0.75) { return vec2<f32>(0.5, 0.0); }
    let row = clamp(round((at.y - LOWEST) / APART), 0.0, 2.0);
    let up = (at.y - LOWEST - APART * row) / HALF;
    let along = side - 0.455 - 0.011 * row;
    let off = (along - BULBS * clamp(round(along / BULBS), -1.0, 1.0)) / 0.034;
    let bulb = exp(-off * off - 1.3 * up * up);
    // Ribs narrower than two pixels would flicker.
    let sharp = 1.0 - smoothstep(0.25, 0.5, pixel / RIB);
    let turn = at.x / RIB * 6.28319;
    let rib = 1.0 + 0.4 * sharp * cos(turn);
    return vec2<f32>((0.28 + 1.5 * bulb) * (1.0 - 0.7 * up * up) * rib, 0.35 * sharp * sin(turn));
}
