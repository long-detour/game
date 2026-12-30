//! When it goes wrong: rails, trees, grass. It should cost speed and give a fright, not a spin
//! into the sky or a dead stop at every touch.

use car::{Car, Ground, Hit, Input, STEP};
use glam::Vec3;

/// A wall along x = 3 and, if asked, a tree straight ahead; grass left of x = -2.
struct Yard {
    tree: bool,
}

impl Ground for Yard {
    fn at(&self, x: f32, _z: f32) -> Hit {
        if x < -2.0 {
            Hit::grass(0.0, Vec3::Y)
        } else {
            Hit::asphalt(0.0, Vec3::Y)
        }
    }
    fn solid(&self, c: Vec3, radius: f32) -> Option<(Vec3, f32)> {
        if self.tree {
            let away = Vec3::new(c.x, 0.0, c.z + 30.0);
            let depth = radius + 0.35 - away.length();
            return (depth > 0.0).then(|| (away.normalize(), depth));
        }
        (c.x + radius > 3.0).then_some((Vec3::NEG_X, c.x + radius - 3.0))
    }
}

fn thrown(
    kmh: f32,
    degrees: f32,
    tree: bool,
    x: f32,
    input: Input,
    seconds: f32,
) -> (Car, f32, f32, f32) {
    let a = degrees.to_radians();
    let mut car = Car::new(
        Vec3::new(x, 0.0, 0.0),
        Vec3::new(a.sin(), 0.0, -a.cos()),
        Vec3::Y,
    );
    car.vel = car.forward() * kmh / 3.6;
    car.gear = 3;
    for w in &mut car.wheels {
        w.spin = kmh / 3.6 / car::WHEEL_RADIUS
    }
    let (mut high, mut spin, mut hit) = (0.0f32, 0.0f32, 0.0f32);
    for _ in 0..(seconds / STEP) as usize {
        car.step(&input, &Yard { tree });
        high = high.max(car.pos.y);
        spin = spin.max(car.yaw_rate().abs());
        hit = hit.max(car.thump);
        assert!(car.pos.is_finite());
    }
    println!(
        "{kmh} km/h at {degrees} degrees{}: then {:.0} km/h, heading {:.0} degrees, highest {high:.2} m, spun at {spin:.1} rad/s, hit {hit:.1} m/s, x {:.1}",
        if tree { " into a tree" } else { "" },
        car.vel.length() * 3.6,
        car.forward().x.atan2(-car.forward().z).to_degrees(),
        car.pos.x
    );
    (car, high, spin, hit)
}

#[test]
fn scrapes_along_a_rail() {
    for (kmh, degrees) in [(60.0, 5.0), (100.0, 8.0), (100.0, 20.0), (140.0, 12.0)] {
        let (car, high, spin, _) = thrown(kmh, degrees, false, 0.0, Input::default(), 2.0);
        assert!(car.pos.x < 3.0, "went through the rail");
        assert!(high < 1.0 && spin < 4.5);
        assert!(car.vel.length() * 3.6 > kmh * 0.5, "a graze stopped it");
        assert!((car.rot * Vec3::Y).y > 0.9, "fell over");
    }
}

#[test]
fn hits_a_tree() {
    for x in [0.0, 0.6] {
        let (car, high, spin, hit) = thrown(80.0, 0.0, true, x, Input::default(), 4.0);
        assert!(high < 1.4 && spin < 8.0 && hit > 5.0);
        assert!((car.rot * Vec3::Y).y > 0.9, "fell over");
    }
}

#[test]
fn comes_back_from_the_grass() {
    // A wheel or two on the grass at speed, steering back gently.
    let go = Input {
        throttle: 1.0,
        steer: 0.3,
        ..Input::default()
    };
    let (car, _, spin, _) = thrown(90.0, -4.0, false, -1.5, go, 1.2);
    assert!(spin < 1.2 && car.sideslip().abs() < 0.3);
}
