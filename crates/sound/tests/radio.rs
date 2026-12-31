//! Measures the radio: its pitch, its beat, and how loud it is beside the car.
//! `cargo test -p sound --test radio -- --ignored` writes a minute and a half of each station
//! into `target/sound/`.

use sound::{Drive, STATIONS, Synth};

const RATE: f32 = 48_000.0;

fn listen(station: usize, skip: f32, seconds: f32, drive: Drive, car: f32) -> Vec<[f32; 2]> {
    let mut synth = Synth::new(RATE);
    (synth.mix.engine, synth.mix.tyres) = (car, car);
    (synth.mix.wind, synth.mix.evening) = (car, car);
    synth.set(drive);
    synth.tune(station);
    let mut out = Vec::new();
    while (out.len() as f32) < (skip + seconds) * RATE {
        let (mut l, mut r) = ([0.0; 800], [0.0; 800]);
        synth.render(&mut l, &mut r);
        out.extend(l.iter().zip(r).map(|(&l, r)| [l, r]));
    }
    out.split_off((skip * RATE) as usize)
}

fn db(samples: &[[f32; 2]]) -> f32 {
    let power = samples.iter().map(|s| s[0] * s[0]).sum::<f32>() / samples.len() as f32;
    10.0 * power.max(1e-12).log10()
}

fn cruise() -> Drive {
    Drive {
        speed: 22.0,
        rpm: 2400.0,
        throttle: 0.35,
        gear: 4,
        contact: 1.0,
        ..Drive::default()
    }
}

#[test]
fn off_is_silent() {
    assert!(db(&listen(0, 1.0, 1.0, Drive::default(), 0.0)) < -100.0);
    let mut synth = Synth::new(RATE);
    (synth.mix.engine, synth.mix.tyres) = (0.0, 0.0);
    (synth.mix.wind, synth.mix.evening) = (0.0, 0.0);
    let hear = |synth: &mut Synth, seconds: f32| {
        let n = (seconds * RATE) as usize;
        let (mut l, mut r) = (vec![0.0; n], vec![0.0; n]);
        synth.render(&mut l, &mut r);
        db(&l[n / 2..].iter().map(|&s| [s, s]).collect::<Vec<_>>())
    };
    synth.tune(1);
    assert!(hear(&mut synth, 6.0) > -50.0);
    synth.tune(0);
    assert!(hear(&mut synth, 2.0) < -100.0);
}

#[test]
fn heard_over_the_car_and_the_car_through_it() {
    let car = db(&listen(0, 2.0, 4.0, cruise(), 1.0));
    let mut levels = Vec::new();
    for station in 1..=STATIONS.len() {
        // A verse in, when everybody plays.
        let all = listen(station, 60.0, 20.0, Drive::default(), 0.0);
        let most = all.iter().flatten().fold(0.0f32, |m, s| m.max(s.abs()));
        let over = db(&all) - car;
        println!(
            "{}: {over:.1} dB over a cruising car, peak {most:.2}",
            STATIONS[station - 1].name
        );
        levels.push((over, most));
    }
    for (over, most) in levels {
        assert!(
            (-2.5..2.5).contains(&over) && most < 0.8,
            "{over} dB, {most}"
        );
    }
}

/// How much of each of the twelve notes there is, from its octaves between 110 and 1760 Hz.
fn notes(samples: &[[f32; 2]], cents: f32) -> [f32; 12] {
    let mut out = [0.0; 12];
    for midi in 45..93 {
        let hz = 440.0 * 2f32.powf((midi as f32 - 69.0 + cents / 100.0) / 12.0);
        // One second at a time.
        for part in samples.as_chunks::<48_000>().0 {
            let (mut re, mut im) = (0.0f64, 0.0f64);
            let turn = std::f64::consts::TAU * f64::from(hz) / f64::from(RATE);
            for (i, s) in part.iter().enumerate() {
                let window = 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / f64::from(RATE)).cos();
                let (sin, cos) = (turn * i as f64).sin_cos();
                re += f64::from(s[0]) * window * cos;
                im += f64::from(s[0]) * window * sin;
            }
            out[midi % 12] += (re * re + im * im) as f32;
        }
    }
    out
}

#[test]
fn in_tune_and_in_key() {
    std::thread::scope(|scope| {
        for (station, tonic) in [(1, 7), (2, 0), (3, 5)] {
            scope.spawn(move || {
                let all = listen(station, 40.0, 12.0, Drive::default(), 0.0);
                let heard = notes(&all, 0.0);
                let between: f32 = notes(&all, 50.0).iter().sum();
                let sum: f32 = heard.iter().sum();
                let key: f32 = [0, 2, 4, 5, 7, 9, 11]
                    .iter()
                    .map(|d| heard[(tonic + d) % 12])
                    .sum();
                println!(
                    "station {station}: {:.2} in key, {:.2} between notes",
                    key / sum,
                    between / sum
                );
                assert!(key / sum > 0.88, "station {station}: {}", key / sum);
                assert!(between / sum < 0.35, "station {station}: {}", between / sum);
            });
        }
    });
}

#[test]
#[ignore = "writes WAV files"]
fn write_wavs() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/sound");
    std::fs::create_dir_all(folder).unwrap();
    std::thread::scope(|scope| {
        for station in 1..=STATIONS.len() {
            scope.spawn(move || {
                let start = std::time::Instant::now();
                let all = listen(station, 0.0, 90.0, Drive::default(), 0.0);
                println!(
                    "station {station}: {:.0} times faster than it plays",
                    90.0 / start.elapsed().as_secs_f32()
                );
                let size = all.len() as u32 * 4;
                let mut wav = Vec::new();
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
                std::fs::write(format!("{folder}/radio-{station}.wav"), wav).unwrap();
            });
        }
    });
}
