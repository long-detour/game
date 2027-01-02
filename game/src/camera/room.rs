//! What speed and the boost do to the camera behind the car. The numbers are measured on a game whose
//! speed feels right: it hardly changes in town and a lot at 200 km/h.

/// Where that is: the view in degrees, and how far behind the car's middle and above it, in metres.
pub struct Room {
    pub view: f32,
    pub back: f32,
    pub up: f32,
}

/// Standing. Just over the roof, so that the road rushes towards you.
pub const STILL: Room = Room {
    view: 62.0,
    back: 4.2,
    up: 1.43,
};
/// What 200 km/h, m/s, add to it, and how late they do.
const FAST: f32 = 55.6;
const WIDER: (f32, f32) = (9.6, 2.1);
const HIGHER: (f32, f32) = (0.32, 1.6);

/// At `speed`, with so much of the boost: then it opens at once and drops down to the road.
pub fn room(speed: f32, pushed: f32) -> Room {
    let fast = (speed / FAST).clamp(0.0, 1.2);
    Room {
        view: STILL.view + WIDER.0 * fast.powf(WIDER.1) + 9.0 * pushed,
        back: STILL.back + fast - 0.15 * pushed,
        up: STILL.up + HIGHER.0 * fast.powf(HIGHER.1) - 0.30 * pushed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_opens_late_and_drops_with_the_boost() {
        for (kmh, pushed, view, up) in [
            (0.0, 0.0, 62.0, 1.43),
            (50.0, 0.0, 62.4, 1.47),
            (100.0, 0.0, 64.2, 1.53),
            (150.0, 0.0, 67.3, 1.61),
            (200.0, 0.0, 71.6, 1.75),
            (100.0, 1.0, 72.3, 1.27),
            (160.0, 1.0, 77.0, 1.26),
        ] {
            let now = room(kmh / 3.6, pushed);
            println!("{kmh} {pushed}: {:.1} {:.2}", now.view, now.up);
            assert!((now.view - view).abs() < 1.2 && (now.up - up).abs() < 0.10);
        }
    }
}
