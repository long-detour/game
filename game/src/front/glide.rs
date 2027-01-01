//! The camera in the title screen: slowly to and fro on the side where the sun stands behind the car,
//! or all the way round while somebody looks at the car. When they drive off it flies to where the
//! driving camera (`camera.rs`) already is, which goes on by itself underneath.

use super::{Front, page};
use crate::{
    camera::{Fixed, MainCamera},
    drive::Drive,
    night::Fill,
    world::TheRoad,
};
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

/// Seconds to fly behind the car, or back out.
const FLIES: f32 = 1.5;
/// Radians round the car, from behind it and to the right: the middle of its way in the title, how
/// far it goes to each side of that, and seconds there and back.
const MIDDLE: f32 = 0.66;
const SWINGS: f32 = 0.28;
const LASTS: f32 = 76.0;
/// Radians a second, all the way round.
const SPIN: f32 = 0.11;
/// Metres away and radians up: in the title, and to look at the car.
const TITLE: (f32, f32) = (7.5, 0.06);
const CLOSE: (f32, f32) = (6.7, 0.15);
/// As tangents of half the view: its height, and the least width the car needs on a narrow screen.
const TALL: f32 = 0.33;
const ACROSS: f32 = 0.37;
/// Where the car is in the picture, -1 to 1 to the right and up: beside the menu, or on a phone held
/// upright above it.
const BESIDE: Vec2 = Vec2::new(0.27, -0.10);
const ABOVE: Vec2 = Vec2::new(0.0, 0.24);

/// Lumens beside the camera, in the shade of a car that has the sun behind it, and metres across.
const SHINES: f32 = 4.2e5;
const WIDTH: f32 = 1.2;

#[derive(Resource)]
pub struct Glide {
    /// 1 is round the car, 0 where one drives from.
    share: f32,
    time: f32,
    /// Radians round the car, metres away, radians up.
    round: f32,
    far: f32,
    up: f32,
}

/// What the camera sees from one place, and its view from the top to the bottom, radians.
#[derive(Clone, Copy)]
struct Seen {
    place: Transform,
    fov: f32,
}

/// The car's middle, and the ways behind it and to its right, both level.
#[derive(Clone, Copy)]
struct About {
    middle: Vec3,
    back: Vec3,
    right: Vec3,
}

impl About {
    fn new(car: Transform) -> Self {
        let back = car.back().with_y(0.0).normalize_or(Vec3::Z);
        Self {
            middle: car.translation + Vec3::Y * 0.6,
            back,
            right: Vec3::Y.cross(back),
        }
    }

    /// Radians round the car, and metres from its middle: level, and up.
    fn round(&self, eye: Vec3) -> Vec3 {
        let way = eye - self.middle;
        let (back, right) = (way.dot(self.back), way.dot(self.right));
        Vec3::new(right.atan2(back), back.hypot(right), way.y)
    }

    fn eye(
        &self,
        Vec3 {
            x: round,
            y: far,
            z: up,
        }: Vec3,
    ) -> Vec3 {
        let (sin, cos) = round.sin_cos();
        self.middle + (self.right * sin + self.back * cos) * far + Vec3::Y * up
    }
}

/// The short way round.
fn turn(radians: f32) -> f32 {
    (radians + PI).rem_euclid(TAU) - PI
}

impl Glide {
    pub fn new(title: bool) -> Self {
        Self {
            share: f32::from(u8::from(title)),
            time: 0.0,
            round: MIDDLE + SWINGS,
            far: TITLE.0,
            up: TITLE.1,
        }
    }

    /// `shows` is while somebody looks at the car; `calm` leaves out all that moves by itself.
    fn step(&mut self, away: bool, shows: bool, calm: bool, dt: f32) {
        let goal = f32::from(u8::from(away));
        let most = if calm { 1.0 } else { dt / FLIES };
        self.share += (goal - self.share).clamp(-most, most);
        let ease = if calm { 1.0 } else { 1.0 - (-dt / 0.7).exp() };
        if shows {
            self.round += page::turned() + if calm { 0.0 } else { SPIN * dt };
        } else if away {
            self.time += if calm { 0.0 } else { dt };
            let to = MIDDLE + SWINGS * (self.time * TAU / LASTS).cos();
            self.round += turn(to - self.round) * ease;
        }
        let (far, up) = if shows { CLOSE } else { TITLE };
        self.far += (far - self.far) * ease;
        self.up += (up - self.up) * ease;
    }

    /// Between there and where one drives from, in a bow round the car and never through it.
    fn seen(
        &self,
        car: Transform,
        drives: Seen,
        aspect: f32,
        ground: impl Fn(Vec3) -> f32,
    ) -> Seen {
        let t =
            self.share * self.share * self.share * (self.share * (self.share * 6.0 - 15.0) + 10.0);
        let about = About::new(car);
        let (sin, cos) = self.up.sin_cos();
        let (here, there) = (
            Vec3::new(self.round, self.far * cos, self.far * sin),
            about.round(drives.place.translation),
        );
        let way = Vec3::new(turn(here.x - there.x), here.y - there.y, here.z - there.z);
        let mut eye = about.eye(there + way * t);
        eye.y += (ground(eye) + 0.45 - eye.y).max(0.0) * t;
        let tall = TALL.max(ACROSS / aspect);
        let on = if aspect > 1.0 { BESIDE } else { ABOVE };
        let mut round = Transform::from_translation(eye).looking_at(about.middle, Vec3::Y);
        round.rotate_local_y((on.x * tall * aspect).atan());
        round.rotate_local_x(-(on.y * tall).atan());
        Seen {
            place: Transform::from_translation(eye)
                .with_rotation(drives.place.rotation.slerp(round.rotation, t)),
            fov: drives.fov + (2.0 * tall.atan() - drives.fov) * t,
        }
    }
}

/// Photo mode, the replay and whoever is on foot have a camera of their own, which stays theirs.
pub fn glide(
    front: Res<Front>,
    (drive, road): (Res<Drive>, Res<TheRoad>),
    time: Res<Time<Real>>,
    mut glide: ResMut<Glide>,
    camera: Single<(&mut Transform, &mut Projection), (With<MainCamera>, Without<Fixed>)>,
) {
    let shows = *front != Front::Driving && page::shows();
    let away = shows || *front == Front::Title;
    if !away && glide.share == 0.0 {
        return;
    }
    glide.step(away, shows, page::calm(), time.delta_secs().min(0.05));
    let (mut place, mut lens) = camera.into_inner();
    let Projection::Perspective(lens) = &mut *lens else {
        return;
    };
    let drives = Seen {
        place: *place,
        fov: lens.fov,
    };
    let ground = |at: Vec3| road.0.height(at.x, at.z);
    let seen = glide.seen(drive.pose(), drives, lens.aspect_ratio, ground);
    (*place, lens.fov) = (seen.place, seen.fov);
}

/// At night a light behind the car shows what one drives (`night.rs`). When the camera goes round the
/// car it comes along, by day too, or the side one looks at would be black.
pub fn light(
    glide: Res<Glide>,
    drive: Res<Drive>,
    camera: Single<&Transform, (With<MainCamera>, Without<Fill>)>,
    fill: Single<(&mut Transform, &mut PointLight), With<Fill>>,
) {
    let (mut place, mut light) = fill.into_inner();
    if glide.share == 0.0 && light.radius == 0.0 {
        return;
    }
    light.radius = glide.share * WIDTH;
    light.intensity = light.intensity.max(glide.share * SHINES);
    let middle = About::new(drive.pose()).middle;
    let beside = middle.lerp(camera.translation, 0.6) + camera.left() * 1.5 + Vec3::Y * 1.8;
    place.translation = place.translation.lerp(beside, glide.share);
}

#[cfg(test)]
mod tests {
    use super::*;

    const WIDE: f32 = 16.0 / 9.0;

    fn car() -> Transform {
        Transform::from_xyz(30.0, 2.0, -7.0).with_rotation(Quat::from_rotation_y(0.8))
    }

    /// As in `camera.rs`, for a car that stands.
    fn behind(car: Transform) -> Seen {
        let eye = car.translation + car.back() * 4.2 + Vec3::Y * 1.34;
        let look = car.translation + car.forward() * 6.0 + Vec3::Y * 0.55;
        Seen {
            place: Transform::from_translation(eye).looking_at(look, Vec3::Y),
            fov: 62f32.to_radians(),
        }
    }

    /// Where the car's middle is in the picture, -1 to 1 each way.
    fn on(seen: Seen, aspect: f32) -> Vec2 {
        let inside = seen.place.to_matrix().inverse();
        let at = inside.transform_point3(car().translation + Vec3::Y * 0.6);
        let half = (seen.fov * 0.5).tan();
        Vec2::new(at.x / aspect, at.y) / (-at.z * half)
    }

    #[test]
    fn the_car_stands_beside_the_menu() {
        for (aspect, wanted) in [(WIDE, BESIDE), (390.0 / 844.0, ABOVE)] {
            let seen = Glide::new(true).seen(car(), behind(car()), aspect, |_| 2.0);
            let on = on(seen, aspect);
            assert!(on.distance(wanted) < 0.06, "{on} and not {wanted}");
        }
    }

    #[test]
    fn it_flies_behind_the_car_and_not_through_it() {
        let mut glide = Glide::new(true);
        let (mut before, mut frames) = (None::<Transform>, 0);
        while glide.share > 0.0 {
            glide.step(false, false, false, 1.0 / 60.0);
            let seen = glide.seen(car(), behind(car()), WIDE, |_| 2.0);
            let far = seen.place.translation.distance(car().translation);
            assert!(far > 3.5, "{far} m from the car");
            assert!(on(seen, WIDE).abs().max_element() < 0.6);
            if let Some(before) = before {
                let step = seen.place.translation.distance(before.translation);
                assert!(step < 0.35, "{step} m in one frame");
            }
            before = Some(seen.place);
            frames += 1;
        }
        assert!((85..=95).contains(&frames), "{frames} frames");
        let (last, wanted) = (before.unwrap(), behind(car()).place);
        assert!(last.translation.distance(wanted.translation) < 0.001);
        assert!(last.rotation.angle_between(wanted.rotation) < 0.001);
    }

    #[test]
    fn nothing_moves_by_itself_for_whoever_wants_it_calm() {
        let mut glide = Glide::new(true);
        glide.step(true, false, true, 0.016);
        let round = glide.round;
        for _ in 0..600 {
            glide.step(true, false, true, 0.016);
        }
        assert_eq!(glide.round, round);
        glide.step(false, false, true, 0.016);
        assert_eq!(glide.share, 0.0);
    }
}
