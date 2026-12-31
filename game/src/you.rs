//! You, at the wheel: seen through the windows, and from the driver's seat your hands on the rim.

use crate::{
    camera::{Fixed, MainCamera, View},
    car_body::rim,
    drive::{Drive, DriveSet},
    person::{self, Clothes, HEAD, Hat, Held, Person, Pose, Skin},
};
use bevy::prelude::*;

pub struct YouPlugin;

impl Plugin for YouPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn)
            .add_systems(Update, sit.after(DriveSet));
    }
}

const CLOTHES: Clothes = Clothes {
    skin: 0xc79a7c,
    hair: 0x2a1b13,
    long: 0.0,
    hat: Hat::None,
    jacket: 0x37424c,
    trousers: 0x2b2d33,
    shoes: 0x3b2a20,
    pack: 0x2b2d33,
};

/// Where the feet of somebody would be who sits there, and stands up.
const SEAT: Vec3 = Vec3::new(-0.33, -0.51, 0.04);
/// How far round the rim a hand goes with the wheel before it takes hold again, radians.
const REACH: f32 = 1.0;

#[derive(Resource)]
struct You(Person);

fn spawn(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, skin: Res<Skin>) {
    let body = meshes.add(person::mesh(&CLOTHES));
    let person = skin.person(&mut commands, body);
    commands.insert_resource(You(person));
}

/// How they sit: `steer` is how far the front wheels point to the right, and `push` how hard the
/// road pushes, to the right and ahead, in g.
fn at_the_wheel(steer: f32, push: Vec2) -> Pose {
    let mut pose = Pose::sit();
    pose.turns[person::HIPS] *=
        Quat::from_rotation_z(push.x * 0.05) * Quat::from_rotation_x(push.y * 0.05);
    // Into the bend, before the car gets there.
    pose.turns[HEAD] = Quat::from_rotation_y((-steer * 1.6).clamp(-0.5, 0.5)) * pose.turns[HEAD];
    for i in 0..2 {
        // At ten to two; far round, they let the rim slide through.
        let turned = rim(steer, REACH);
        let side = [-1.0, 1.0][i];
        // The palm outside it, and the knuckles beyond, so that the fingers close behind it.
        let hand = turned.transform_point(Vec3::new(side * 1.02, 0.46, -0.25)) - SEAT;
        pose.reach(i, hand, turned.rotation * Vec3::new(-side, -0.4, 0.0));
    }
    pose
}

fn sit(
    (drive, you, view): (Res<Drive>, Res<You>, Res<View>),
    time: Res<Time>,
    // Photo mode and the like take the camera out of the car.
    away: Query<(), (With<MainCamera>, With<Fixed>)>,
    mut people: Query<(&mut Transform, &mut Visibility, &mut Held)>,
    mut push: Local<Vec2>,
) {
    let Ok((mut at, mut seen, mut held)) = people.get_mut(you.0.whole) else {
        return;
    };
    seen.set_if_neq(if drive.empty {
        Visibility::Hidden
    } else {
        Visibility::Visible
    });
    if drive.empty {
        return;
    }
    let car = &drive.car;
    let pose = drive.pose();
    *at = pose * Transform::from_translation(SEAT);
    let felt = Vec2::new(car.felt.x, car.felt.z) / 9.81;
    let share = 1.0 - (-time.delta_secs() * 5.0).exp();
    *push = push.lerp(felt.clamp_length_max(2.0), share);
    let steer = (car.wheels[0].steer + car.wheels[1].steer) / 2.0;
    held.0 = at_the_wheel(steer, *push);
    // One doesn't see one's own head.
    held.0.headless = *view == View::Seat && away.is_empty();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hands_stay_on_the_rim() {
        for steer in [-0.6, -0.2, 0.0, 0.1, 0.35, 0.6] {
            let pose = at_the_wheel(steer, Vec2::ZERO);
            for i in 0..2 {
                let hand = pose.hand(i) + SEAT;
                let on = rim(steer, REACH)
                    .compute_affine()
                    .inverse()
                    .transform_point3(hand);
                // The palm is round it: a few centimetres from its middle.
                assert!(
                    (on.with_z(0.0).length() - 1.0).abs() < 0.2,
                    "beside the rim"
                );
            }
        }
    }
}
