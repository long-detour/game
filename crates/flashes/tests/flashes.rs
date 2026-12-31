use flashes::{ACROSS, DOWN, Watch, Worst, squares};

/// Lights for each thirtieth of a second, over a part of the picture; the rest stays dark.
fn watch(part: f32, lights: impl IntoIterator<Item = f32>) -> Worst {
    let mut watch = Watch::default();
    for (i, light) in lights.into_iter().enumerate() {
        let picture: Vec<f32> = (0..100)
            .map(|square| {
                if (square as f32) < part * 100.0 {
                    light
                } else {
                    0.0
                }
            })
            .collect();
        watch.see(i as f32 / 30.0, &picture);
    }
    watch.worst()
}

/// The whole picture's light at some times, as measured.
fn measured(part: f32, points: &[(f32, f32)]) -> Worst {
    let mut watch = Watch::default();
    for &(time, light) in points {
        let square = |i: usize| {
            if (i as f32) < part * 100.0 {
                light
            } else {
                0.0
            }
        };
        watch.see(time, &(0..100).map(square).collect::<Vec<f32>>());
    }
    watch.worst()
}

/// What tidy-puffin-45 measured on a real screen: the first lightning, in the build `dist-6`.
#[test]
fn the_first_lightning_is_too_much() {
    let light = [
        (0.0, 0.013),
        (0.5, 0.013),
        (0.53, 0.307),
        (0.62, 0.068),
        (0.65, 0.207),
        (0.73, 0.051),
        (0.77, 0.198),
        (1.5, 0.013),
    ];
    let worst = measured(0.48, &light);
    assert_eq!(worst.flashes, 3);
    assert!(worst.too_many());
}

/// And the one that came after it, in `dist-8`.
#[test]
fn one_flash_that_fades_is_fine() {
    let light = [
        (0.0, 0.013),
        (0.5, 0.013),
        (0.53, 0.261),
        (0.63, 0.185),
        (0.93, 0.071),
        (1.33, 0.024),
        (2.0, 0.013),
    ];
    assert_eq!(measured(1.0, &light).flashes, 1);
}

#[test]
fn a_small_light_may_blink() {
    let blink = |i: usize| if i % 6 < 3 { 0.9 } else { 0.1 };
    assert!(!watch(0.2, (0..90).map(blink)).too_many());
    assert!(watch(0.3, (0..90).map(blink)).too_many());
}

#[test]
fn slow_or_faint_changes_are_fine() {
    let wave = |hertz: f32, deep: f32| {
        move |i: usize| 0.3 + deep * (i as f32 / 30.0 * hertz * std::f32::consts::TAU).sin()
    };
    assert!(!watch(1.0, (0..300).map(wave(1.0, 0.3))).too_many());
    assert!(!watch(1.0, (0..300).map(wave(8.0, 0.045))).too_many());
    assert!(watch(1.0, (0..300).map(wave(8.0, 0.06))).too_many());
    // Counted as often as it is, at any speed in between.
    assert_eq!(watch(1.0, (0..300).map(wave(5.0, 0.2))).flashes, 5);
}

#[test]
fn the_sun_coming_up_is_no_flash() {
    assert_eq!(watch(1.0, (0..300).map(|i| i as f32 / 300.0)).flashes, 0);
}

#[test]
fn squares_of_a_picture() {
    let (width, height) = (96, 54);
    let pixels: Vec<u8> = (0..width * height)
        .flat_map(|i| {
            if i % width < width / 2 {
                [255; 4]
            } else {
                [0, 0, 0, 255]
            }
        })
        .collect();
    let lights = squares(width, &pixels);
    assert_eq!(lights.len(), ACROSS * DOWN);
    assert!((lights[0] - 1.0).abs() < 1e-4 && lights[ACROSS - 1] == 0.0);
}
