//! A dog's bark: a short, rough push of breath through a throat that opens and closes.

use crate::{
    Around,
    dsp::{Noise, Svf},
};
use std::f32::consts::TAU;

/// Seconds from one bark to the next, and how long one is.
const NEXT: f32 = 0.34;
const LONG: f32 = 0.19;

pub struct Bark {
    rate: f32,
    age: f32,
    loud: f32,
    phase: f32,
    noise: Noise,
    throat: [Svf; 3],
}

impl Bark {
    pub fn new(rate: f32) -> Self {
        Self {
            rate,
            age: 9.0,
            loud: 0.0,
            phase: 0.0,
            noise: Noise::new(907),
            throat: std::array::from_fn(|_| Svf::new(rate)),
        }
    }

    pub fn set(&mut self, now: &Around) {
        if now.ting >= 3.0 {
            (self.age, self.loud) = (0.0, (now.ting - 3.0).clamp(0.0, 1.0));
        }
    }

    pub fn next(&mut self) -> f32 {
        if self.age > 2.0 * NEXT + 0.3 {
            return 0.0;
        }
        self.age += 1.0 / self.rate;
        // Two of them, the second a little higher.
        let second = self.age > NEXT;
        let t = if second { self.age - NEXT } else { self.age };
        let share = t / LONG;
        // Up at once, and falling as the breath runs out.
        let pitch = (330.0 + 190.0 * (-(t - 0.035).powi(2) / 0.0012).exp() - 420.0 * t).max(150.0);
        let pitch = pitch * if second { 1.07 } else { 1.0 };
        self.phase = (self.phase + pitch / self.rate).fract();
        // A voice with an edge, and rough: every other push is weaker.
        let voice = (self.phase * TAU).sin() + 0.35 * (self.phase * TAU * 0.5).sin();
        let voice = (voice * 3.2 + 0.5).tanh() - 0.3;
        let push = (t / 0.012).min(1.0) * (1.0 - share).max(0.0).powf(0.8);
        let source = (voice + 0.55 * self.noise.next()) * push;
        // The mouth opens and shuts: ah to oh.
        let open = (share.min(1.0) * TAU * 0.5).sin();
        let [chest, mouth, teeth] = &mut self.throat;
        let sound = chest.next(source, 480.0 + 380.0 * open, 2.2).band
            + 0.65 * mouth.next(source, 1150.0 + 450.0 * open, 2.8).band
            + 0.22 * teeth.next(source, 2700.0, 1.8).band;
        sound * self.loud * 0.30
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_barks_twice_and_is_quiet() {
        let mut bark = Bark::new(48_000.0);
        bark.set(&Around {
            ting: 3.9,
            ..Around::default()
        });
        let sound: Vec<f32> = (0..48_000).map(|_| bark.next()).collect();
        let peak = |from: f32, to: f32| {
            let of = |s: f32| (s * 48_000.0) as usize;
            sound[of(from)..of(to)]
                .iter()
                .fold(0.0f32, |a, b| a.max(b.abs()))
        };
        let (first, gap, second, after) = (
            peak(0.0, 0.19),
            peak(0.27, 0.33),
            peak(0.34, 0.53),
            peak(0.9, 1.0),
        );
        println!("{first} {gap} {second} {after}");
        assert!((0.12..0.7).contains(&first) && (0.12..0.7).contains(&second));
        assert!(gap < 0.1 * first && after < 1e-4);
    }
}
