//! A damaged car sounds damaged: measured, as nobody here has ears.

use sound::{Drive, Synth};

const RATE: f32 = 48_000.0;

/// Two seconds of a steady drive once it has settled, the engine alone or the tyres alone.
fn hear(engine: bool, drive: Drive) -> Vec<f32> {
    let mut synth = Synth::new(RATE);
    let mix = &mut synth.mix;
    (mix.wind, mix.evening) = (0.0, 0.0);
    (mix.engine, mix.tyres) = if engine { (1.0, 0.0) } else { (0.0, 1.0) };
    synth.set(drive);
    let (mut l, mut r) = (vec![0.0; 192_000], vec![0.0; 192_000]);
    synth.render(&mut l, &mut r);
    l.split_off(96_000)
}

fn drive(speed: f32, rub: f32, weak: f32) -> Drive {
    Drive {
        speed,
        rpm: 2400.0,
        throttle: 0.5,
        gear: 3,
        contact: 1.0,
        rub,
        weak,
        ..Drive::default()
    }
}

fn db(s: &[f32]) -> f32 {
    let power = s.iter().map(|s| s * s).sum::<f32>() / s.len() as f32;
    10.0 * power.max(1e-12).log10()
}

/// How much of one pitch there is in it.
fn tone(s: &[f32], hz: f32) -> f32 {
    let (mut re, mut im) = (0.0f64, 0.0f64);
    for (i, &x) in s.iter().enumerate() {
        let t = std::f64::consts::TAU * f64::from(hz) * i as f64 / f64::from(RATE);
        re += f64::from(x) * t.cos();
        im += f64::from(x) * t.sin();
    }
    (2.0 * (re * re + im * im).sqrt() / s.len() as f64) as f32
}

/// How loud it is, a hundred times a second.
fn swell(s: &[f32]) -> Vec<f32> {
    s.chunks(480).map(|c| 10f32.powf(db(c) / 20.0)).collect()
}

#[test]
fn metal_rubs_once_a_turn() {
    let still = db(&hear(false, drive(0.0, 1.0, 0.0)));
    let whole = db(&hear(false, drive(8.0, 0.0, 0.0)));
    let little = db(&hear(false, drive(8.0, 0.2, 0.0)));
    let s = hear(false, drive(8.0, 1.0, 0.0));
    println!(
        "still {still:.1} dB, whole {whole:.1}, rubs a little {little:.1}, hard {:.1}",
        db(&s)
    );
    assert!(still < -80.0 && little > whole + 3.0 && db(&s) > little + 2.0);
    // At 8 m/s a wheel turns four times a second.
    let loud = swell(&s);
    let middle = loud.iter().sum::<f32>() / loud.len() as f32;
    let at = |hz: f32| {
        let (mut re, mut im) = (0.0, 0.0);
        for (i, x) in loud.iter().enumerate() {
            let t = std::f32::consts::TAU * hz * i as f32 / 100.0;
            re += (x - middle) * t.cos();
            im += (x - middle) * t.sin();
        }
        re.hypot(im)
    };
    println!(
        "swells at 4 Hz {:.2}, at 3 Hz {:.2}, at 5.5 Hz {:.2}",
        at(4.0),
        at(3.0),
        at(5.5)
    );
    assert!(at(4.0) > 4.0 * at(3.0).max(at(5.5)));
}

#[test]
fn a_weak_engine_stumbles() {
    // One cylinder fires every second turn: 20 times a second at 2400 rpm.
    let own = |weak: f32| {
        let s = hear(true, drive(20.0, 0.0, weak));
        println!(
            "weak {weak}: {:.1} dB, stumbles {:.4}",
            db(&s),
            tone(&s, 20.0) + tone(&s, 40.0)
        );
        (tone(&s, 20.0) + tone(&s, 40.0), db(&s))
    };
    let (whole, little, much) = (own(0.0), own(0.15), own(0.45));
    assert!(little.0 > 1.3 * whole.0 && much.0 > 2.0 * whole.0);
    assert!((much.1 - whole.1).abs() < 4.0, "it still runs");
}

/// Pulling away with a wing on the tyre and a hurt engine.
#[test]
#[ignore = "writes a file to listen to"]
fn write_it_down() {
    let mut synth = Synth::new(RATE);
    let mut wav = b"RIFF".to_vec();
    let bytes = 480_000u32 * 2;
    wav.extend((36 + bytes).to_le_bytes());
    wav.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
    wav.extend((RATE as u32).to_le_bytes());
    wav.extend((RATE as u32 * 2).to_le_bytes());
    wav.extend(b"\x02\0\x10\0data");
    wav.extend(bytes.to_le_bytes());
    for i in 0..600 {
        let speed = i as f32 / 40.0;
        synth.set(Drive {
            rpm: 1200.0 + 160.0 * speed,
            ..drive(speed, 0.7, 0.25)
        });
        let (mut l, mut r) = ([0.0; 800], [0.0; 800]);
        synth.render(&mut l, &mut r);
        wav.extend(l.iter().flat_map(|s| ((s * 32_000.0) as i16).to_le_bytes()));
    }
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/sound");
    std::fs::create_dir_all(folder).unwrap();
    std::fs::write(format!("{folder}/limping.wav"), wav).unwrap();
}
