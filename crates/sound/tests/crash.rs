//! Measures what a crash sounds like. `-- --ignored` writes it into target/sound/ to listen to.

use sound::{Drive, Smash, Synth};

const RATE: f32 = 48_000.0;
const FRAME: usize = 800;

/// Two seconds, a sixtieth at a time; `each` gets the frame's number.
fn hear(only: bool, each: impl Fn(usize) -> Smash) -> Vec<f32> {
    let mut synth = Synth::new(RATE);
    if only {
        (synth.mix.engine, synth.mix.tyres) = (0.0, 0.0);
        (synth.mix.wind, synth.mix.evening) = (0.0, 0.0);
    } else {
        synth.set(Drive {
            speed: 22.0,
            rpm: 2400.0,
            throttle: 0.35,
            gear: 4,
            contact: 1.0,
            ..Drive::default()
        });
    }
    // The sound fades in at first.
    let (mut l, mut r) = (vec![0.0; 96_000], vec![0.0; 96_000]);
    synth.render(&mut l, &mut r);
    let mut out = vec![];
    for i in 0..120 {
        synth.smash(each(i));
        let (mut l, mut r) = ([0.0; FRAME], [0.0; FRAME]);
        synth.render(&mut l, &mut r);
        out.extend(l);
    }
    out
}

fn db(s: &[f32]) -> f32 {
    let power = s.iter().map(|s| s * s).sum::<f32>() / s.len() as f32;
    10.0 * power.max(1e-12).log10()
}

/// This many kilojoules, shared out over a fifteenth of a second, as a crash into a tree does.
fn blow(kj: f32) -> impl Fn(usize) -> Smash {
    move |i| Smash {
        metal: if i < 4 { kj / 4.0 } else { 0.0 },
        ..Smash::default()
    }
}

/// Where half of the sound is above, in Hz: how often it crosses zero.
fn pitch(s: &[f32]) -> f32 {
    let turns = s.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count();
    turns as f32 / s.len() as f32 * RATE
}

#[test]
fn nothing_smashed_is_silent() {
    assert!(db(&hear(true, |_| Smash::default())) < -100.0);
}

#[test]
fn a_harder_crash_is_louder_and_all_of_them_end() {
    let cruise = db(&hear(false, |_| Smash::default()));
    let mut last = f32::MIN;
    for kj in [1.0, 10.0, 100.0, 400.0] {
        let all = hear(true, blow(kj));
        let (now, later) = (db(&all[..12_000]), db(&all[84_000..]));
        let most = all.iter().fold(0.0f32, |m, s| m.max(s.abs()));
        println!(
            "{kj} kJ: {:.1} dB over a cruising car, {later:.1} dB at the end, peak {most:.2}, {:.0} Hz",
            now - cruise,
            pitch(&all[..12_000])
        );
        assert!(now >= last && most < 1.0 && later < -55.0);
        last = now;
    }
    assert!((8.0..26.0).contains(&(last - cruise)), "it's a crash");
}

#[test]
fn glass_is_high_and_a_scrape_goes_on() {
    let glass = hear(true, |i| Smash {
        glass: f32::from(u8::from(i == 0)),
        ..Smash::default()
    });
    let scrape = hear(true, |i| Smash {
        scrape: if i < 60 { 0.8 } else { 0.0 },
        ..Smash::default()
    });
    println!(
        "glass {:.0} Hz {:.1} dB; scrape {:.0} Hz {:.1} dB",
        pitch(&glass[..4800]),
        db(&glass[..4800]),
        pitch(&scrape[4800..40_000]),
        db(&scrape[4800..40_000])
    );
    assert!(pitch(&glass[..4800]) > 2500.0);
    assert!(db(&scrape[4800..40_000]) > -35.0 && db(&scrape[60_000..]) < -80.0);
}

#[test]
fn a_cone_is_a_dull_knock_that_ends() {
    let cone = |hard| {
        hear(true, move |i| Smash {
            plastic: if i == 0 { hard } else { 0.0 },
            ..Smash::default()
        })
    };
    let (soft, hard) = (cone(0.3), cone(1.0));
    let peak = hard.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    let cruise = db(&hear(false, |_| Smash::default()));
    println!(
        "a cone {:.0} Hz, {:.1} dB over a cruising car, peak {peak:.2}",
        pitch(&hard[..4800]),
        db(&hard[..4800]) - cruise
    );
    assert!((150.0..900.0).contains(&pitch(&hard[..4800])) && peak < 1.0);
    assert!(db(&hard[..4800]) > db(&soft[..4800]) + 6.0);
    assert!(db(&hard[..4800]) > cruise && db(&hard[24_000..]) < -80.0);
}

#[test]
fn a_bush_rustles() {
    let bush = hear(true, |i| Smash {
        leaves: if i == 0 { 1.0 } else { 0.0 },
        ..Smash::default()
    });
    let cruise = db(&hear(false, |_| Smash::default()));
    let peak = bush.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    println!(
        "a bush {:.0} Hz, {:.1} dB over a cruising car, peak {peak:.2}",
        pitch(&bush[..9600]),
        db(&bush[..9600]) - cruise
    );
    assert!(pitch(&bush[..9600]) > 1500.0 && peak < 1.0);
    assert!((-6.0..6.0).contains(&(db(&bush[..9600]) - cruise)));
    assert!(db(&bush[72_000..]) < -80.0);
}

#[test]
fn a_lake_is_a_blow_and_then_spray() {
    let lake = hear(true, |i| Smash {
        water: if i == 0 { 1.0 } else { 0.0 },
        ..Smash::default()
    });
    let cruise = db(&hear(false, |_| Smash::default()));
    let peak = lake.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    println!(
        "a splash {:.0} Hz, then {:.0} Hz, {:.1} dB over a cruising car, peak {peak:.2}",
        pitch(&lake[..4800]),
        pitch(&lake[12_000..24_000]),
        db(&lake[..9600]) - cruise
    );
    assert!(pitch(&lake[..4800]) < pitch(&lake[12_000..24_000]) && peak < 1.0);
    assert!((3.0..16.0).contains(&(db(&lake[..9600]) - cruise)));
    assert!(db(&lake[..9600]) > db(&lake[24_000..33_600]) + 6.0);
}

/// A tree at 50 km/h with both headlights, then a rail.
#[test]
#[ignore = "writes a file to listen to"]
fn write_it_down() {
    let all = hear(false, |i| Smash {
        metal: if i < 4 { 25.0 } else { 0.0 },
        glass: if i == 2 { 2.0 } else { 0.0 },
        scrape: if i > 60 { 0.7 } else { 0.0 },
        ..Smash::default()
    });
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/sound");
    std::fs::create_dir_all(folder).unwrap();
    let mut wav = b"RIFF".to_vec();
    let bytes = all.len() as u32 * 2;
    wav.extend((36 + bytes).to_le_bytes());
    wav.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
    wav.extend((RATE as u32).to_le_bytes());
    wav.extend((RATE as u32 * 2).to_le_bytes());
    wav.extend(b"\x02\0\x10\0data");
    wav.extend(bytes.to_le_bytes());
    wav.extend(
        all.iter()
            .flat_map(|s| ((s * 32_000.0) as i16).to_le_bytes()),
    );
    std::fs::write(format!("{folder}/crash.wav"), wav).unwrap();
}
