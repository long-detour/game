//! Small, repeatable noise for land and scattering.

use glam::Vec2;

pub fn smoothstep(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// 0 to 1, the same for the same three numbers.
pub fn hash(x: i32, y: i32, seed: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1)
        ^ (y as u32).wrapping_mul(0x85EB_CA77)
        ^ seed.wrapping_mul(0xC2B2_AE3D);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h >> 8) as f32 / (1u32 << 24) as f32
}

/// Sixteen directions all round: looking one up is much quicker than a sine and a cosine.
const WAYS: [(f32, f32); 16] = [
    (0.980785, 0.195090),
    (0.831470, 0.555570),
    (0.555570, 0.831470),
    (0.195090, 0.980785),
    (-0.195090, 0.980785),
    (-0.555570, 0.831470),
    (-0.831470, 0.555570),
    (-0.980785, 0.195090),
    (-0.980785, -0.195090),
    (-0.831470, -0.555570),
    (-0.555570, -0.831470),
    (-0.195090, -0.980785),
    (0.195090, -0.980785),
    (0.555570, -0.831470),
    (0.831470, -0.555570),
    (0.980785, -0.195090),
];

/// Smooth noise from -1 to 1, one bump a metre: scale the point for bigger ones.
pub fn noise(p: Vec2, seed: u32) -> f32 {
    let cell = p.floor();
    let f = p - cell;
    let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    let (x, y) = (cell.x as i32, cell.y as i32);
    let gradient = |dx: i32, dy: i32| {
        let (gx, gy) = WAYS[(hash(x + dx, y + dy, seed) * 16.0) as usize];
        gx * (f.x - dx as f32) + gy * (f.y - dy as f32)
    };
    let top = lerp(gradient(0, 0), gradient(1, 0), u.x);
    let bottom = lerp(gradient(0, 1), gradient(1, 1), u.x);
    lerp(top, bottom, u.y) * 1.5
}

/// Several sizes of `noise` together, the biggest one bump per `size` metres.
pub fn hills(x: f32, z: f32, size: f32, octaves: u32, seed: u32) -> f32 {
    let mut p = Vec2::new(x, z) / size;
    let (mut sum, mut strength) = (0.0, 1.0);
    for octave in 0..octaves {
        sum += strength * noise(p, seed + octave);
        // Turned each time, so the bumps don't line up.
        p = Vec2::new(p.x * 1.6 - p.y * 1.2, p.x * 1.2 + p.y * 1.6) + 17.3;
        strength *= 0.48;
    }
    sum
}

/// 0 to 1, always the same for the same numbers.
pub fn unit(a: u32, b: u32) -> f32 {
    let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    ((h ^ (h >> 15)) >> 8) as f32 / 16_777_216.0
}
