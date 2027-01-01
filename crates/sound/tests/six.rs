//! The other cars' straight six from its loops, measured as the V8 is in `howl.rs`.
//! `cargo test -p sound --test six -- --ignored --nocapture` writes its steps into `target/sound/`.

use sound::{Drive, Kind, Mix, Synth};

const RATE: f32 = 48_000.0;
const SIX: &[u8] = include_bytes!("../revs/ironvale.revs");
const V8: &[u8] = include_bytes!("../revs/howl.revs");

/// One second of the engine alone, once it has settled.
fn steady(file: &[u8], kind: Kind, rpm: f32, throttle: f32) -> Vec<[f32; 2]> {
    let mut synth = Synth::new(RATE);
    assert!(synth.engine(file, kind));
    synth.mix = Mix {
        tyres: 0.0,
        wind: 0.0,
        evening: 0.0,
        around: 0.0,
        ..Mix::default()
    };
    synth.set(Drive {
        rpm,
        throttle,
        contact: 1.0,
        ..Drive::default()
    });
    let (mut l, mut r) = (vec![0.0; 105_600], vec![0.0; 105_600]);
    synth.render(&mut l, &mut r);
    l.into_iter()
        .zip(r)
        .skip(57_600)
        .map(|(l, r)| [l, r])
        .collect()
}

fn db(samples: &[[f32; 2]]) -> f32 {
    let sum: f32 = samples.iter().flatten().map(|s| s * s).sum();
    10.0 * (sum / (2 * samples.len()) as f32).max(1e-12).log10()
}

/// The share of it at this pitch.
fn at(samples: &[[f32; 2]], hz: f32) -> f32 {
    let (mut a, mut b) = (0.0, 0.0);
    for (i, s) in samples.iter().enumerate() {
        let turn = std::f32::consts::TAU * (hz * i as f32 / RATE).fract();
        a += (s[0] + s[1]) * turn.cos();
        b += (s[0] + s[1]) * turn.sin();
    }
    (a * a + b * b).sqrt() / samples.len() as f32
}

#[test]
fn it_idles_pulls_and_lifts_as_loudly_as_the_v8() {
    for (six, v8, gas) in [
        (900.0, 700.0, 0.0),
        (3000.0, 2600.0, 1.0),
        (6500.0, 5800.0, 1.0),
        (3500.0, 3000.0, 0.0),
    ] {
        let (a, b) = (
            db(&steady(SIX, Kind::Six, six, gas)),
            db(&steady(V8, Kind::V8, v8, gas)),
        );
        println!("{six}: six {a:.1}, V8 {b:.1} dB");
        assert!((a - b).abs() < 3.0 && a > -26.0);
    }
}

/// Three cylinders fire in each turn of the crank: that's the note you know a six by.
#[test]
fn it_is_heard_as_a_six() {
    for rpm in [2000.0, 3000.0, 4000.0] {
        let heard = steady(SIX, Kind::Six, rpm, 1.0);
        let (fires, four) = (at(&heard, rpm / 20.0), at(&heard, rpm / 15.0));
        println!("{rpm}: {fires:.4} at three a turn, {four:.4} at four");
        assert!(fires > 2.0 * four);
    }
}
