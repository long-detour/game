//! The pickup's V8, measured: how loud it idles, pulls and lifts, where its weight lies, and the boost.
//! `cargo test -p sound --test howl -- --ignored` also writes a drive into `target/sound/howl.wav`.

use sound::{Drive, Kind, Mix, Synth};

const RATE: f32 = 48_000.0;
const HOWL: &[u8] = include_bytes!("../revs/howl.revs");

fn play(mix: Mix, seconds: f32, mut at: impl FnMut(f32) -> Drive) -> Vec<[f32; 2]> {
    let mut synth = Synth::new(RATE);
    assert!(synth.engine(HOWL, Kind::V8));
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
    // As in a game whose sound one likes to hear for long: pulling it changes its voice, not by much its
    // loudness. Before, it was 15 dB, and idling got lost.
    assert!((-1.0..4.0).contains(&(pull - idle)) && (1.0..6.0).contains(&(pull - lift)));
    assert!((top - pull).abs() < 3.0 && top < -12.0);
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
    assert!(!Synth::new(RATE).engine(b"revs", Kind::V8));
    assert!(!Synth::new(RATE).engine(&HOWL[..HOWL.len() / 2], Kind::V8));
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

/// Idling, a pull through three gears, the foot lifted with a flame, and the boost: as the game sends it.
fn drive_at(t: f32) -> Drive {
    let (rpm, throttle) = match t {
        t if t < 3.0 => (720.0, 0.0),
        t if t < 6.0 => (900.0 + 1550.0 * (t - 3.0), 1.0),
        t if t < 9.5 => (3600.0 + 560.0 * (t - 6.0), 1.0),
        t if t < 12.0 => (4000.0 + 300.0 * (t - 9.5), 1.0),
        t if t < 15.0 => (4700.0 - 700.0 * (t - 12.0), 0.0),
        t if t < 19.0 => (2600.0 + 500.0 * (t - 15.0), 1.0),
        _ => (2400.0, 0.25),
    };
    let speed = ((t - 3.0) * 4.5).clamp(0.0, 42.0);
    Drive {
        rpm,
        throttle,
        speed,
        contact: 1.0,
        gear: 1 + i32::from(t > 6.0) + i32::from(t > 9.5),
        pushed: f32::from(u8::from((15.5..19.0).contains(&t))),
        burst: f32::from(u8::from(
            [6.0, 9.5, 12.05, 12.3]
                .iter()
                .any(|at| (0.0..0.0167).contains(&(t - at))),
        )),
        ..Drive::default()
    }
}

#[test]
#[ignore = "writes a WAV file"]
fn write_a_drive() {
    let all = play(Mix::default(), 22.0, drive_at);
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/sound");
    std::fs::create_dir_all(folder).unwrap();
    let size = all.len() as u32 * 4;
    let mut wav = b"RIFF".to_vec();
    wav.extend((36 + size).to_le_bytes());
    wav.extend(b"WAVEfmt \x10\0\0\0\x01\0\x02\0");
    wav.extend((RATE as u32).to_le_bytes());
    wav.extend((RATE as u32 * 4).to_le_bytes());
    wav.extend(b"\x04\0\x10\0data");
    wav.extend(size.to_le_bytes());
    for s in all.iter().flatten() {
        wav.extend(((s * 32_000.0) as i16).to_le_bytes());
    }
    std::fs::write(format!("{folder}/howl.wav"), wav).unwrap();
}
