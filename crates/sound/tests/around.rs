//! Measures what goes on around the car: rain, thunder, another car, horns.

use sound::{Around, Drive, Synth};

const RATE: f32 = 48_000.0;

/// Only the surroundings, in frames of a sixtieth of a second.
fn hear(seconds: f32, mut each: impl FnMut(f32, &mut Synth)) -> Vec<[f32; 2]> {
    let mut synth = Synth::new(RATE);
    (synth.mix.engine, synth.mix.tyres) = (0.0, 0.0);
    (synth.mix.wind, synth.mix.evening) = (0.0, 0.0);
    let mut out = Vec::new();
    while (out.len() as f32) < seconds * RATE {
        each(out.len() as f32 / RATE, &mut synth);
        let (mut l, mut r) = ([0.0; 800], [0.0; 800]);
        synth.render(&mut l, &mut r);
        out.extend(l.iter().zip(r).map(|(&l, r)| [l, r]));
    }
    out
}

fn db(samples: &[[f32; 2]], side: usize) -> f32 {
    let power = samples.iter().map(|s| s[side] * s[side]).sum::<f32>() / samples.len() as f32;
    10.0 * power.max(1e-12).log10()
}

fn part(all: &[[f32; 2]], from: f32, to: f32) -> &[[f32; 2]] {
    &all[(from * RATE) as usize..(to * RATE) as usize]
}

/// A cruising car, for comparison.
fn cruise() -> f32 {
    let mut synth = Synth::new(RATE);
    synth.set(Drive {
        speed: 22.0,
        rpm: 2400.0,
        throttle: 0.35,
        gear: 4,
        contact: 1.0,
        ..Drive::default()
    });
    let (mut l, mut r) = (vec![0.0; 144_000], vec![0.0; 144_000]);
    synth.render(&mut l, &mut r);
    db(&l[96_000..].iter().map(|&s| [s, s]).collect::<Vec<_>>(), 0)
}

#[test]
fn an_empty_dry_road_is_silent() {
    assert!(db(&hear(1.0, |_, _| ()), 0) < -100.0);
}

#[test]
fn harder_rain_is_louder_but_not_deafening() {
    let levels = [0.25, 0.5, 1.0].map(|rain| {
        let all = hear(3.0, |_, synth| {
            synth.around(Around {
                rain,
                ..Around::default()
            });
        });
        db(part(&all, 2.0, 3.0), 0) - cruise()
    });
    println!("rain beside a cruising car: {levels:.1?} dB");
    assert!(levels.windows(2).all(|w| w[1] > w[0] + 2.0));
    assert!((-6.0..3.0).contains(&levels[2]));
}

#[test]
fn thunder_comes_late_and_is_louder_from_nearby() {
    let strike = |metres: f32| {
        let mut struck = false;
        hear(14.0, |_, synth| {
            if !struck {
                synth.thunder(metres);
                struck = true;
            }
        })
    };
    let (near, far) = (strike(200.0), strike(2000.0));
    let first = |all: &[[f32; 2]]| all.iter().position(|s| s[0].abs() > 0.003).unwrap();
    let after = [&near, &far].map(|all| first(all) as f32 / RATE);
    let loud = [&near, &far].map(|all| {
        let from = first(all) as f32 / RATE;
        db(part(all, from, from + 1.5), 0) - cruise()
    });
    println!("thunder after {after:.2?} s, {loud:.1?} dB beside a cruising car");
    assert!((0.55..0.75).contains(&after[0]) && (5.7..6.3).contains(&after[1]));
    assert!(loud[0] > loud[1] + 6.0 && loud[1] > -8.0 && loud[0] < 12.0);
}

/// How much of one pitch there is.
fn tone(samples: &[[f32; 2]], hz: f32) -> f32 {
    let (mut re, mut im) = (0.0f64, 0.0f64);
    let n = samples.len() as f64;
    for (i, s) in samples.iter().enumerate() {
        let turn = std::f64::consts::TAU * i as f64;
        let window = 0.5 - 0.5 * (turn / n).cos();
        let (sin, cos) = (turn * f64::from(hz / RATE)).sin_cos();
        re += f64::from(s[0]) * window * cos;
        im += f64::from(s[0]) * window * sin;
    }
    ((re * re + im * im).sqrt() / n) as f32
}

#[test]
fn a_car_goes_by() {
    // It comes towards us on the left at 45 m/s, its horn on, and passes after two seconds.
    let all = hear(4.0, |t, synth| {
        synth.around(Around {
            right: -3.5,
            ahead: 90.0 - 45.0 * t,
            speed: 22.0,
            rpm: 2500.0,
            other_horn: 1.0,
            ..Around::default()
        });
    });
    let [before, beside, after] =
        [(0.9, 1.2), (1.9, 2.2), (2.9, 3.2)].map(|(a, b)| part(&all, a, b));
    let levels = [before, beside, after].map(|s| db(s, 0) - cruise());
    println!(
        "before, beside, after: {levels:.1?} dB; the other ear {:.1}",
        db(beside, 1) - cruise()
    );
    assert!(levels[1] > levels[0] + 6.0 && levels[1] > levels[2] + 6.0);
    assert!(db(beside, 0) > db(beside, 1) + 2.0);
    assert!((-3.0..12.0).contains(&levels[1]));
    let quiet = hear(1.0, |_, synth| {
        synth.around(Around {
            right: -3.5,
            ahead: 0.0,
            speed: 22.0,
            rpm: 2500.0,
            ..Around::default()
        });
    });
    let quiet = db(part(&quiet, 0.5, 1.0), 0) - cruise();
    println!("beside, without the horn: {quiet:.1} dB");
    assert!((-6.0..6.0).contains(&quiet));
    // The pitch falls from 15 per cent high to 12 per cent low.
    let pitch = |s: &[[f32; 2]], around: std::ops::Range<i32>| {
        around
            .max_by(|&a, &b| tone(s, a as f32).total_cmp(&tone(s, b as f32)))
            .unwrap() as f32
    };
    // The lower of its two trumpets.
    let (coming, going) = (pitch(before, 350..420), pitch(after, 270..345));
    println!("its horn: {coming} Hz, then {going} Hz");
    assert!((1.2..1.4).contains(&(coming / going)));
}

#[test]
fn nothing_clips_when_everything_happens() {
    let all = hear(5.0, |t, synth| {
        if (t * 60.0) as u32 % 90 == 0 {
            synth.thunder(60.0);
        }
        synth.around(Around {
            rain: 1.0,
            horn: 1.0,
            right: 2.5,
            ahead: 0.0,
            speed: 40.0,
            rpm: 6000.0,
            other_horn: 1.0,
            ..Around::default()
        });
    });
    assert!(all.iter().flatten().all(|s| s.is_finite() && s.abs() < 1.0));
}

#[test]
fn wings_clap_softly_and_are_gone() {
    let heard = hear(4.0, |t, synth| {
        synth.around(Around {
            wings: if t < 0.5 {
                0.0
            } else {
                (-(t - 0.5) * 1.1).exp()
            },
            ..Around::default()
        });
    });
    let (before, first, last) = (
        part(&heard, 0.0, 0.5),
        part(&heard, 0.55, 1.2),
        part(&heard, 3.6, 4.0),
    );
    assert!(db(before, 0) < -100.0);
    // To be heard over a car that rolls along, without drowning it.
    let over = db(first, 0) - cruise();
    assert!((-14.0..2.0).contains(&over), "{over} dB over the car");
    assert!(db(last, 0) < db(first, 0) - 20.0);
}

/// On every ground a step is heard, and over before the next one.
#[test]
fn steps_are_heard_one_by_one() {
    for soft in [0.0, 1.0, 2.0, 3.0, 4.0, 5.0] {
        let heard = hear(1.5, |t, synth| {
            let lands = (0.5..0.51).contains(&t);
            synth.around(Around {
                step: if lands { 0.5 } else { 0.0 },
                soft,
                ..Around::default()
            });
        });
        let (step, after) = (part(&heard, 0.5, 0.6), part(&heard, 1.3, 1.5));
        println!("ground {soft}: {} dB, car {} dB", db(step, 0), cruise());
        assert!((-20.0..0.0).contains(&(db(step, 0) - cruise())));
        assert!(db(after, 0) < db(step, 0) - 30.0);
    }
}

/// The latch, then the thud as it falls shut, and then nothing.
#[test]
fn a_door_opens_and_falls_shut() {
    let heard = hear(2.5, |t, synth| {
        synth.around(Around {
            door: if t < 0.01 { 1.0 } else { 0.0 },
            ..Around::default()
        });
    });
    let [opens, between, shuts, after] = [(0.0, 0.1), (0.4, 0.7), (0.75, 0.85), (1.8, 2.5)]
        .map(|(from, to)| db(part(&heard, from, to), 0) - cruise());
    println!("a door: {opens:.0} dB, {between:.0}, {shuts:.0}, {after:.0}, beside a cruising car");
    assert!((-24.0..0.0).contains(&opens) && (-8.0..8.0).contains(&shuts));
    assert!(shuts > opens + 5.0 && between < opens - 20.0 && after < shuts - 40.0);
}

#[test]
fn a_fire_crackles_and_only_beside_it() {
    let fire = |near: f32| {
        hear(3.0, |_, synth| {
            synth.around(Around {
                fire: near,
                ..Around::default()
            });
        })
    };
    let beside = fire(1.0);
    let steady = part(&beside, 1.0, 3.0);
    // Cracks stand out of the roar: the loudest hundredth of a second far above the middle one.
    let mut loud: Vec<f32> = steady.chunks(480).map(|c| db(c, 0)).collect();
    loud.sort_by(f32::total_cmp);
    let (middle, most) = (loud[loud.len() / 2], loud[loud.len() - 1]);
    println!(
        "fire {} dB, car {} dB, cracks {} over the middle",
        db(steady, 0),
        cruise(),
        most - middle
    );
    assert!((-24.0..-6.0).contains(&(db(steady, 0) - cruise())));
    assert!(most - middle > 6.0);
    assert!(db(&fire(0.0), 0) < -100.0);
}

/// Waves come and go at the shore, softer than the car, and only at night there's a loon in between.
#[test]
fn the_lake_laps_and_at_night_a_loon_calls() {
    let lake = |shore: f32, night: f32| {
        hear(24.0, |_, synth| {
            synth.around(Around {
                shore,
                night,
                ..Around::default()
            });
        })
    };
    let day = lake(1.0, 0.0);
    let steady = part(&day, 2.0, 24.0);
    let mut waves: Vec<f32> = steady.chunks(12_000).map(|c| db(c, 0)).collect();
    waves.sort_by(f32::total_cmp);
    let (calm, high) = (waves[waves.len() / 8], waves[waves.len() - 3]);
    println!(
        "lake {:.0} dB beside a cruising car, a wave {high:.0}, between them {calm:.0}",
        db(steady, 0) - cruise()
    );
    assert!((-30.0..-10.0).contains(&(db(steady, 0) - cruise())));
    assert!(high - calm > 5.0, "it only hisses");
    // Around the pitch of the loon's long note, which the waves hardly touch.
    let note = |all: &[[f32; 2]]| {
        let (mut s, mut c) = (0.0, 0.0);
        let mut most = 0.0f32;
        for (i, x) in all.iter().enumerate() {
            let turn = i as f32 / RATE * 975.0 * std::f32::consts::TAU;
            (s, c) = (
                s * 0.9995 + x[0] * turn.sin(),
                c * 0.9995 + x[0] * turn.cos(),
            );
            most = most.max(s.hypot(c));
        }
        20.0 * most.log10()
    };
    let (by_day, by_night) = (note(steady), note(part(&lake(1.0, 1.0), 2.0, 24.0)));
    println!("at the loon's pitch: {by_day:.0} dB by day, {by_night:.0} at night");
    assert!(by_night > by_day + 6.0);
    assert!(db(&lake(0.0, 1.0), 0) < -100.0);
}

#[test]
fn the_cafe_plays_inside_and_hums_through_the_wall() {
    let cafe = |near: f32| {
        let all = hear(9.0, |_, synth| {
            synth.around(Around {
                cafe: near,
                ..Around::default()
            });
        });
        part(&all, 1.0, 9.0).to_vec()
    };
    let (inside, wall, gone) = (cafe(1.0), cafe(0.5), cafe(0.0));
    // What's left of a sound when each sample is taken from the next: mostly what's high.
    let dull = |sound: &[[f32; 2]]| {
        let high: Vec<[f32; 2]> = (sound.windows(2))
            .map(|w| [w[1][0] - w[0][0], 0.0])
            .collect();
        db(sound, 0) - db(&high, 0)
    };
    let loud = [&inside, &wall].map(|sound| db(sound, 0) - cruise());
    println!(
        "inside {loud:.1?} dB beside a cruising car, dull by {:.1} and {:.1} dB",
        dull(&inside),
        dull(&wall)
    );
    assert!((-14.0..0.0).contains(&loud[0]) && loud[1] < loud[0] - 6.0);
    assert!(dull(&wall) > dull(&inside) + 3.0);
    assert!(db(&gone, 0) < -100.0);
    assert!(inside.iter().all(|s| s[0].abs() < 0.9));
}

#[test]
fn a_bell_and_a_cup_ring_once_and_are_over() {
    for (what, ting, lasts) in [("the bell", 1.0, 1.0), ("a cup", 2.0, 0.2)] {
        let heard = hear(4.0, |t, synth| {
            let now = (t - 1.0).abs() < 0.009;
            synth.around(Around {
                ting: if now { ting } else { 0.0 },
                ..Around::default()
            });
        });
        let ring = db(part(&heard, 1.0, 1.0 + lasts), 0) - cruise();
        let after = db(part(&heard, 3.6, 4.0), 0) - cruise();
        println!("{what}: {ring:.0} dB, {after:.0} dB later");
        assert!(
            (-24.0..2.0).contains(&ring) && after < ring - 20.0,
            "{what}"
        );
    }
}

/// One hears it after the light, softly, and it's over soon.
#[test]
fn fireworks_thud_later_from_far_off() {
    let mut lit = false;
    let heard = hear(8.0, |_, synth| {
        if !lit {
            synth.bang(515.0);
            lit = true;
        }
    });
    let [before, thud, after] = [(0.0, 1.4), (1.5, 1.8), (7.0, 8.0)]
        .map(|(from, to)| db(part(&heard, from, to), 0) - cruise());
    println!("fireworks: {before:.0} dB, {thud:.0}, {after:.0}, beside a cruising car");
    assert!(before < -60.0 && after < -50.0);
    assert!((-14.0..3.0).contains(&thud));
}

#[test]
fn a_train_across_the_water_is_soft_and_has_a_horn() {
    let train = |train: f32, whistle: f32| {
        hear(4.0, |_, synth| {
            synth.around(Around {
                train,
                whistle,
                ..Around::default()
            });
        })
    };
    let (rolls, blows) = (train(0.35, 0.0), train(0.35, 0.35));
    let (wheels, horn) = (
        db(part(&rolls, 1.5, 4.0), 0) - cruise(),
        db(part(&blows, 1.5, 4.0), 0) - cruise(),
    );
    println!("train {wheels:.0} dB beside a cruising car, with its horn {horn:.0}");
    assert!((-32.0..-8.0).contains(&wheels), "{wheels}");
    assert!(horn > wheels + 1.0 && horn < -4.0, "{horn}");
    assert!(db(&train(0.0, 0.0), 0) < -100.0);
}
