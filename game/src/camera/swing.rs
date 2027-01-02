//! The camera behind the car waits when the car turns, then follows softly, as if on a spring: so one
//! sees the car turn in while the picture is calm.

/// How hard it's pulled, 1/s, and how much it's held back: 1 and more never swings past.
const PULL: f32 = 9.2;
const HOLD: f32 = 1.2;

#[derive(Clone, Copy, Default)]
pub struct Swing {
    /// How fast the camera turns, radians/s.
    rate: f32,
}

impl Swing {
    /// How far it turns in `dt` seconds towards what's `turn` away.
    pub fn by(&mut self, turn: f32, dt: f32) -> f32 {
        // In small steps, or a late frame would throw it about.
        let steps = (dt / 0.01).ceil().max(1.0);
        let step = dt / steps;
        let mut done = 0.0;
        for _ in 0..steps as u32 {
            let pull = PULL * PULL * (turn - done) - 2.0 * HOLD * PULL * self.rate;
            self.rate += pull * step;
            done += self.rate * step;
        }
        done
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Measured on a game that feels right, at 105 km/h with the key held for 0.7 s. Seconds after it goes
    /// down, and how far the car and the camera have turned, degrees.
    const MEASURED: [(f32, f32, f32); 9] = [
        (0.0, 0.0, 0.0),
        (0.06, 0.1, 0.0),
        (0.11, 0.7, 0.1),
        (0.20, 2.4, 0.4),
        (0.31, 6.0, 1.4),
        (0.40, 10.0, 3.3),
        (0.70, 22.0, 12.0),
        (0.76, 26.0, 15.0),
        (0.95, 30.0, 22.0),
    ];

    #[test]
    fn it_waits_and_follows_as_measured() {
        for frame in [1.0 / 60.0, 1.0 / 30.0, 1.0 / 120.0] {
            let (mut swing, mut camera, mut now) = (Swing::default(), 0.0, 0.0);
            for pair in MEASURED.windows(2) {
                let ((from, a, _), (to, b, seen)) = (pair[0], pair[1]);
                while now + frame <= to + 1e-4 {
                    now += frame;
                    let car = a + (b - a) * ((now - from) / (to - from)).min(1.0);
                    camera += swing.by(car - camera, frame);
                }
                println!("{to:.2} s: {camera:.1} ({seen})");
                assert!((camera - seen).abs() < 1.6);
            }
        }
    }
}
