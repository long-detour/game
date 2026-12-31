//! What changes for your ears in the driver's seat. Measured, as nobody here has any.

use sound::{Around, Drive, Synth};

const RATE: f32 = 48_000.0;

/// Four seconds at 80 km/h in the rain; from half a second on the wipers go up and back once.
fn hear(inside: f32, wiping: bool, rain: f32) -> Vec<f32> {
    let mut synth = Synth::new(RATE);
    synth.set(Drive {
        speed: 22.0,
        rpm: 2400.0,
        throttle: 0.35,
        gear: 4,
        contact: 1.0,
        ..Drive::default()
    });
    let mut out = vec![];
    for i in 0..360 {
        let at = (i as f32 / 60.0 - 2.5) / 1.3;
        synth.around(Around {
            rain,
            inside,
            wiper: if wiping && at >= 0.0 { at } else { 99.0 },
            ..Around::default()
        });
        let (mut l, mut r) = ([0.0; 800], [0.0; 800]);
        synth.render(&mut l, &mut r);
        out.extend(l);
    }
    out.split_off(96_000)
}

fn db(s: &[f32]) -> f32 {
    let power = s.iter().map(|s| s * s).sum::<f32>() / s.len() as f32;
    10.0 * power.max(1e-12).log10()
}

/// Only what's above about 3000 Hz.
fn high(s: &[f32]) -> Vec<f32> {
    let mut low = [0.0f32; 2];
    s.iter()
        .map(|x| {
            low[0] += (x - low[0]) * 0.33;
            let once = x - low[0];
            low[1] += (once - low[1]) * 0.33;
            once - low[1]
        })
        .collect()
}

#[test]
fn windows_keep_the_high_notes_out() {
    let (out, inside) = (hear(0.0, false, 0.0), hear(1.0, false, 0.0));
    let (all, bright) = (db(&inside) - db(&out), db(&high(&inside)) - db(&high(&out)));
    println!("inside: {all:.1} dB in all, {bright:.1} dB above 3 kHz");
    assert!(all.abs() < 4.0 && bright < -6.0);
}

#[test]
fn wipers_swish_up_and_back() {
    let difference = |inside: f32| -> Vec<f32> {
        let (with, without) = (hear(inside, true, 0.8), hear(inside, false, 0.8));
        with.iter().zip(&without).map(|(a, b)| a - b).collect()
    };
    let (seat, outside) = (difference(1.0), difference(0.0));
    let tenth = |s: &[f32], from: f32| db(&s[(from * RATE) as usize..][..4800]);
    // It starts half a second in, is fastest a quarter and three quarters through, turns between.
    let (up, turns, back, over) = (
        tenth(&seat, 0.5 + 0.275),
        tenth(&seat, 0.5 + 0.60),
        tenth(&seat, 0.5 + 0.925),
        tenth(&seat, 2.2),
    );
    let rain = db(&hear(1.0, false, 0.8));
    println!(
        "rain {rain:.1} dB; up {up:.1}, turns {turns:.1}, back {back:.1}, over {over:.1}; from outside {:.1}",
        tenth(&outside, 0.775)
    );
    assert!(up > turns + 6.0 && back > turns + 6.0 && over < -90.0);
    assert!((-14.0..2.0).contains(&(up - rain)), "heard, not loud");
    assert!(tenth(&outside, 0.775) < up - 12.0);
}
