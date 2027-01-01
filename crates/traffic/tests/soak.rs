//! Twenty minutes with different others each time: `cargo test -p traffic --test soak`.

use car::{Car, STEP};
use robot::{Style, Track, keys};
use traffic::Traffic;
use wreck::Wreck;

#[test]
fn a_long_drive_with_anybody() {
    let style = Style {
        lane: 1.8,
        top: 22.0,
        bends: 2.5,
        ..Style::default()
    };
    std::thread::scope(|scope| {
        for seed in [1, 2, 3, 4] {
            let style = &style;
            scope.spawn(move || {
                let track = Track::default();
                let f = track.0.at(6.0);
                let mut car = Car::new(f.pos + f.right * 1.8, f.fwd, f.up);
                let mut wreck = Wreck::new();
                let mut traffic = Traffic::new(&track.0, 6.0, 150.0, seed);
                let (mut knocks, mut hardest, mut slow) = (0, 0.0f32, 0.0);
                let mut people = std::collections::HashSet::new();
                let mut s = 6.0;
                for i in 0..(300.0 / STEP) as usize {
                    if i % 6 == 0 {
                        s = track.0.nearest(car.pos.x, car.pos.z).0;
                    }
                    // As the autopilot does: no faster than whoever is in front.
                    let pace = traffic.pace(s, car.speed()).min(style.top);
                    let input = keys(&car, &track.0, &Style { top: pace, ..*style });
                    car.step(&input, &track);
                    traffic.step((&mut car, &mut wreck), &track.0, &track);
                    if let Some(knock) = car.knock.take() {
                        knocks += 1;
                        hardest = hardest.max(knock.speed);
                    }
                    slow += if car.speed() < 3.0 { STEP } else { 0.0 };
                    people.extend(traffic.others.iter().map(|other| other.life));
                }
                println!(
                    "seed {seed}: {s:.0} m in 5 min, {} others, {knocks} knocks, hardest {hardest:.1} m/s, slow for {slow:.0} s",
                    people.len()
                );
                assert!(s > 3000.0, "stuck behind somebody");
                assert!(slow < 20.0 && hardest < 1.0);
                // Not even gently: once it sat on somebody's bumper for a minute.
                assert!(knocks < 5, "{knocks} times somebody's bumper");
            });
        }
    });
}
