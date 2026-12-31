//! Nobody here has ears, so the tests measure instead: pitch, loudness, brightness.
//! `cargo test -p sound -- --ignored` also writes WAVs into `target/sound/` for a person.

use sound::{Drive, Ground, Mix, Synth};

const RATE: f32 = 48_000.0;

fn play(mix: Mix, seconds: f32, mut at: impl FnMut(f32) -> Drive) -> Vec<[f32; 2]> {
    let mut synth = Synth::new(RATE);
    synth.mix = mix;
    let mut out = Vec::new();
    // One update a frame, as in the game.
    while (out.len() as f32) < seconds * RATE {
        synth.set(at(out.len() as f32 / RATE));
        let (mut l, mut r) = ([0.0; 800], [0.0; 800]);
        synth.render(&mut l, &mut r);
        out.extend(l.iter().zip(r).map(|(&l, r)| [l, r]));
    }
    out
}

const ONLY_ENGINE: Mix = Mix {
    engine: 1.0,
    tyres: 0.0,
    wind: 0.0,
    evening: 0.0,
    radio: 0.0,
    around: 0.0,
    crash: 0.0,
};
const ONLY_TYRES: Mix = Mix {
    engine: 0.0,
    tyres: 1.0,
    wind: 0.0,
    evening: 0.0,
    radio: 0.0,
    around: 0.0,
    crash: 0.0,
};
const ONLY_WIND: Mix = Mix {
    engine: 0.0,
    tyres: 0.0,
    wind: 1.0,
    evening: 0.0,
    radio: 0.0,
    around: 0.0,
    crash: 0.0,
};

/// One second of a steady state, once it has settled.
fn steady(mix: Mix, drive: Drive) -> Vec<f32> {
    let all = play(mix, 2.2, |_| drive);
    all[all.len() - RATE as usize..]
        .iter()
        .map(|s| s[0])
        .collect()
}

fn db(samples: &[f32]) -> f32 {
    let power = samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32;
    10.0 * power.max(1e-12).log10()
}

/// How much of one pitch there is.
fn tone(samples: &[f32], hz: f32) -> f32 {
    let (mut re, mut im) = (0.0f64, 0.0f64);
    let n = samples.len() as f64;
    for (i, &s) in samples.iter().enumerate() {
        let t = std::f64::consts::TAU * f64::from(hz) * i as f64 / f64::from(RATE);
        let window = 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / n).cos();
        re += f64::from(s) * t.cos() * window;
        im += f64::from(s) * t.sin() * window;
    }
    (4.0 * (re * re + im * im).sqrt() / n) as f32
}

/// The loudness above a pitch, with a simple filter.
fn db_above(samples: &[f32], hz: f32) -> f32 {
    let w = std::f32::consts::TAU * hz / RATE;
    let k = w / (1.0 + w);
    let mut low = [0.0; 2];
    let high: Vec<f32> = samples
        .iter()
        .map(|&s| {
            low[0] += (s - low[0]) * k;
            let h = s - low[0];
            low[1] += (h - low[1]) * k;
            h - low[1]
        })
        .collect();
    db(&high)
}

fn cruise(kmh: f32) -> Drive {
    Drive {
        speed: kmh / 3.6,
        rpm: 1000.0 + kmh * 22.0,
        throttle: 0.3,
        gear: 4,
        contact: 1.0,
        ..Drive::default()
    }
}

#[test]
fn the_note_follows_the_revs() {
    for rpm in [900.0, 1800.0, 3000.0, 4500.0, 6000.0] {
        let drive = Drive {
            rpm,
            throttle: 0.8,
            contact: 1.0,
            ..Drive::default()
        };
        let heard = steady(ONLY_ENGINE, drive);
        // A straight six fires three times a turn.
        let note = rpm / 60.0 * 3.0;
        let [on, below, above] = [1.0, 0.87, 1.13].map(|by| tone(&heard, note * by));
        assert!(
            on > 6.0 * below.max(above),
            "{rpm} rpm: {on} beside {below}, {above}"
        );
    }
}

#[test]
fn the_engine_growls_and_does_not_hum() {
    for (rpm, throttle) in [(1500.0, 0.8), (3000.0, 0.8), (3000.0, 0.0), (5500.0, 1.0)] {
        let heard = steady(
            ONLY_ENGINE,
            Drive {
                rpm,
                throttle,
                contact: 1.0,
                ..Drive::default()
            },
        );
        // Half a turn's worth at a time: 1 is the note, 0.5 and 1.5 the burble.
        let note = rpm / 20.0;
        let parts = [0.5, 1.0, 1.5, 2.0, 3.0, 4.0].map(|n| 20.0 * tone(&heard, note * n).log10());
        println!("{rpm} rpm, throttle {throttle}: {parts:.0?} dB");
        let over = parts[3].max(parts[4]);
        assert!(over > parts[1] - 14.0, "{rpm} rpm: {parts:?}");
    }
}

#[test]
fn small_speakers_can_hear_the_engine() {
    // A laptop plays little under 200 Hz.
    for rpm in [900.0, 2500.0, 5000.0] {
        let drive = Drive {
            rpm,
            throttle: 0.7,
            contact: 1.0,
            ..Drive::default()
        };
        let heard = steady(ONLY_ENGINE, drive);
        let lost = db(&heard) - db_above(&heard, 200.0);
        assert!(lost < 11.0, "{rpm} rpm loses {lost} dB");
    }
}

#[test]
fn pulling_is_louder_and_brighter_than_lifting() {
    let at = |throttle| {
        steady(
            ONLY_ENGINE,
            Drive {
                rpm: 4000.0,
                throttle,
                contact: 1.0,
                ..Drive::default()
            },
        )
    };
    let (pull, lift) = (at(1.0), at(0.0));
    assert!(
        db(&pull) > db(&lift) + 5.0,
        "{} and {}",
        db(&pull),
        db(&lift)
    );
    let bright = |s: &[f32]| db_above(s, 800.0) - db(s);
    assert!(
        bright(&pull) > bright(&lift) + 2.0,
        "{} and {}",
        bright(&pull),
        bright(&lift)
    );
}

#[test]
fn speed_can_be_heard() {
    for mix in [ONLY_TYRES, ONLY_WIND] {
        let levels = [30.0, 60.0, 90.0, 130.0].map(|kmh| db(&steady(mix, cruise(kmh))));
        assert!(levels.windows(2).all(|w| w[1] > w[0] + 2.5), "{levels:?}");
    }
    // The wind overtakes the tyres.
    let gap = |kmh| db(&steady(ONLY_WIND, cruise(kmh))) - db(&steady(ONLY_TYRES, cruise(kmh)));
    assert!(
        gap(130.0) > gap(40.0) + 3.0,
        "{} and {}",
        gap(130.0),
        gap(40.0)
    );
}

#[test]
fn sliding_is_heard_and_gripping_is_not() {
    let at = |slip| {
        steady(
            ONLY_TYRES,
            Drive {
                slip_front: slip,
                slip_rear: slip,
                ..cruise(70.0)
            },
        )
    };
    let (grip, working, slide) = (db(&at(0.0)), db(&at(0.15)), db(&at(0.9)));
    assert!((working - grip).abs() < 1.0, "{grip} and {working}");
    assert!(slide > grip + 6.0, "{grip} and {slide}");
}

#[test]
fn each_ground_has_its_own_sound() {
    let at = |ground| {
        steady(
            ONLY_TYRES,
            Drive {
                ground,
                ..cruise(60.0)
            },
        )
    };
    let bright = |s: &[f32]| db_above(s, 1500.0) - db(s);
    let (asphalt, gravel, grass) = (at(Ground::Asphalt), at(Ground::Gravel), at(Ground::Grass));
    assert!(db(&gravel) > db(&asphalt) + 3.0);
    assert!(bright(&gravel) > bright(&grass) + 6.0);
}

#[test]
fn crickets_when_you_stop() {
    let mix = Mix {
        engine: 0.0,
        tyres: 0.0,
        wind: 0.0,
        evening: 1.0,
        radio: 0.0,
        around: 0.0,
        crash: 0.0,
    };
    let at = |speed| {
        db(&steady(
            mix,
            Drive {
                speed,
                ..Drive::default()
            },
        ))
    };
    let idle = db(&steady(
        ONLY_ENGINE,
        Drive {
            rpm: 900.0,
            contact: 1.0,
            ..Drive::default()
        },
    ));
    println!("evening {} dB beside an idling engine's {idle} dB", at(0.0));
    // Heard beside the idling engine, never over it, and gone on the road.
    assert!((-28.0..-6.0).contains(&(at(0.0) - idle)));
    assert!(at(15.0) < -80.0);
}

#[test]
fn nothing_clicks_or_clips() {
    // Everything changes at once, every quarter of a second.
    let all = play(Mix::default(), 6.0, |t| {
        let odd = (t * 4.0) as i32 % 2 == 1;
        Drive {
            rpm: if odd { 6800.0 } else { 900.0 },
            throttle: if odd { 1.0 } else { 0.0 },
            speed: if odd { 55.0 } else { 0.0 },
            slip_front: if odd { 1.0 } else { 0.0 },
            slip_rear: if odd { 1.0 } else { 0.0 },
            gear: i32::from(odd),
            contact: 1.0,
            bump: if odd { 1.0 } else { 0.0 },
            ..Drive::default()
        }
    });
    assert!(all.iter().flatten().all(|s| s.is_finite() && s.abs() < 1.0));
    // At idle nothing jumps by more than the engine's own puffs do.
    let idle = play(Mix::default(), 3.0, |_| Drive {
        rpm: 850.0,
        contact: 1.0,
        ..Drive::default()
    });
    let step = idle
        .windows(2)
        .map(|w| (w[1][0] - w[0][0]).abs())
        .fold(0.0, f32::max);
    assert!(step < 0.15, "{step}");
}

/// A pull through the gears, a lift, a slide, some gravel and grass.
fn drive_at(t: f32) -> Drive {
    let top = [14.0, 24.0, 35.0, 46.0];
    let mut speed: f32 = 0.0;
    let mut gear = 0;
    let mut throttle = 0.0;
    if t > 1.5 {
        throttle = 1.0;
        speed = 46.0 * (1.0 - (-(t - 1.5) / 9.0).exp());
    }
    while gear < 3 && speed > top[gear] * 0.92 {
        gear += 1;
    }
    let mut d = Drive {
        contact: 1.0,
        gear: gear as i32 + 1,
        ..Drive::default()
    };
    if t > 14.0 {
        throttle = 0.0;
        speed -= (t - 14.0) * 3.0;
    }
    if (16.0..17.5).contains(&t) {
        (d.slip_front, d.slip_rear) = (0.5, 0.9);
    }
    if (18.5..20.0).contains(&t) {
        d.ground = Ground::Gravel;
    }
    if t > 20.0 {
        d.ground = Ground::Grass;
    }
    d.speed = speed.max(0.0);
    d.throttle = throttle;
    d.rpm = (d.speed / top[gear] * 6200.0).max(850.0);
    d
}

#[test]
#[ignore = "writes WAV files"]
fn write_wavs() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/sound");
    std::fs::create_dir_all(folder).unwrap();
    for (name, mix) in [
        ("all", Mix::default()),
        ("engine", ONLY_ENGINE),
        ("tyres", ONLY_TYRES),
        ("wind", ONLY_WIND),
    ] {
        let start = std::time::Instant::now();
        let all = play(mix, 22.0, drive_at);
        let took = start.elapsed().as_secs_f32();
        println!(
            "{name}: {:.1} dB, {:.0} times faster than it plays",
            db(&all.iter().map(|s| s[0]).collect::<Vec<_>>()),
            22.0 / took
        );
        let mut wav = Vec::new();
        let size = all.len() as u32 * 4;
        wav.extend(b"RIFF");
        wav.extend((36 + size).to_le_bytes());
        wav.extend(b"WAVEfmt ");
        wav.extend(16u32.to_le_bytes());
        wav.extend([1u16, 2].map(u16::to_le_bytes).concat());
        wav.extend((RATE as u32).to_le_bytes());
        wav.extend((RATE as u32 * 4).to_le_bytes());
        wav.extend([4u16, 16].map(u16::to_le_bytes).concat());
        wav.extend(b"data");
        wav.extend(size.to_le_bytes());
        for s in all.iter().flatten() {
            wav.extend(((s * 32_000.0) as i16).to_le_bytes());
        }
        std::fs::write(format!("{folder}/{name}.wav"), wav).unwrap();
    }
}
