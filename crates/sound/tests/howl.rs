//! The pickup's V8, measured: how loud it idles, pulls and lifts, where its weight lies, and the boost.
//! `cargo test -p sound --test howl -- --ignored` also writes a drive into `target/sound/howl.wav`.

use sound::{Drive, Mix, Synth};

const RATE: f32 = 48_000.0;
const HOWL: &[u8] = include_bytes!("../revs/howl.revs");

fn play(mix: Mix, seconds: f32, mut at: impl FnMut(f32) -> Drive) -> Vec<[f32; 2]> {
    let mut synth = Synth::new(RATE);
    assert!(synth.engine(HOWL));
    synth.mix = mix;
    let mut out = Vec::new();
    while (out.len() as f32) < seconds * RATE {
        synth.set(at(out.len() as f32 / RATE));
        let (mut l, mut r) = ([0.0; 800], [0.0; 800]);
        synth.render(&mut l, &mut r);
        out.extend(l.iter().zip(r).map(|(&l, r)| [l, r]));
    }
    out
}

/// One second of it, once it has settled.
fn steady(rpm: f32, throttle: f32, pushed: f32) -> Vec<[f32; 2]> {
    let drive = Drive {
        rpm,
        throttle,
        pushed,
        contact: 1.0,
        ..Drive::default()
    };
    let all = play(only_engine(), 2.2, |_| drive);
    all[all.len() - RATE as usize..].to_vec()
}

fn only_engine() -> Mix {
    Mix {
        tyres: 0.0,
        wind: 0.0,
        evening: 0.0,
        radio: 0.0,
        around: 0.0,
        crash: 0.0,
        ..Mix::default()
    }
}

fn db(samples: impl IntoIterator<Item = f32>) -> f32 {
    let (mut sum, mut many) = (0.0, 0.0f32);
    for s in samples {
        sum += s * s;
        many += 1.0;
    }
    10.0 * (sum / many.max(1.0)).max(1e-12).log10()
}

fn all(samples: &[[f32; 2]]) -> f32 {
    db(samples.iter().flatten().copied())
}

/// What's left under this pitch.
fn under(samples: &[[f32; 2]], hz: f32) -> f32 {
    let k = 1.0 - (-std::f32::consts::TAU * hz / RATE).exp();
    let mut low = [0.0; 3];
    db(samples.iter().map(|s| {
        let mut x = (s[0] + s[1]) / 2.0;
        for l in &mut low {
            *l += (x - *l) * k;
            x = *l;
        }
        x
    }))
}

#[test]
fn it_is_never_a_whisper() {
    let [idle, pull, top, lift] = [(700.0, 0.0), (2500.0, 1.0), (5800.0, 1.0), (3000.0, 0.0)]
        .map(|(rpm, gas)| all(&steady(rpm, gas, 0.0)));
    println!("idle {idle:.1}, pull {pull:.1}, top {top:.1}, lifted {lift:.1} dB");
    assert!(idle > -24.0 && lift > -25.0, "{idle} and {lift}");
    assert!((3.0..12.0).contains(&(pull - idle)) && (3.0..12.0).contains(&(pull - lift)));
    assert!(top > pull && top < -9.0);
}

#[test]
fn it_has_weight_and_both_sides() {
    for rpm in [1200.0, 2500.0, 4000.0] {
        let heard = steady(rpm, 1.0, 0.0);
        let deep = under(&heard, 250.0) - all(&heard);
        // Each beat is higher up when it turns faster: 267 Hz at 4,000.
        assert!(deep > -6.0 - rpm / 700.0, "{rpm}: {deep} dB under 250 Hz");
        let apart = db(heard.iter().map(|s| (s[0] - s[1]) / 2.0))
            - db(heard.iter().map(|s| (s[0] + s[1]) / 2.0));
        println!("{rpm}: {deep:.1} dB deep, sides {apart:.1} dB");
        assert!(apart > -10.0);
    }
}

#[test]
fn the_boost_and_the_flames_are_heard() {
    let (plain, boost) = (
        all(&steady(4000.0, 1.0, 0.0)),
        all(&steady(4000.0, 1.0, 1.0)),
    );
    println!("boost {boost:.1} over {plain:.1} dB");
    assert!(boost > plain + 1.5);
    let lifted = |burst| {
        play(only_engine(), 1.0, move |t| Drive {
            rpm: 4500.0,
            contact: 1.0,
            burst: if (0.5..0.516).contains(&t) {
                burst
            } else {
                0.0
            },
            ..Drive::default()
        })
    };
    let part = |s: &[[f32; 2]]| all(&s[24_000..29_000]);
    let (without, with) = (part(&lifted(0.0)), part(&lifted(1.0)));
    println!("a bang {with:.1} over {without:.1} dB");
    assert!(with > without + 4.0);
}

#[test]
fn it_never_clicks_and_a_broken_file_is_refused() {
    assert!(!Synth::new(RATE).engine(b"revs"));
    assert!(!Synth::new(RATE).engine(&HOWL[..HOWL.len() / 2]));
    // Through all its revs, and off and on the gas.
    let sweep = play(only_engine(), 6.0, |t| Drive {
        rpm: 700.0 + 900.0 * t,
        throttle: if (t * 1.5) as i32 % 2 == 0 { 1.0 } else { 0.0 },
        contact: 1.0,
        ..Drive::default()
    });
    assert!(
        sweep
            .iter()
            .flatten()
            .all(|s| s.is_finite() && s.abs() < 1.0)
    );
}
