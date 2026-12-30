//! Placeholder for brisk-sage-99's car: a box on four wheels.

use crate::drive::{Drive, DriveSet};
use bevy::prelude::*;

#[derive(Component)]
struct Body;
#[derive(Component)]
struct WheelOf(usize);

pub struct CarBodyPlugin;

impl Plugin for CarBodyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn)
            .add_systems(Update, place.after(DriveSet));
    }
}

fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let paint = materials.add(Color::srgb(0.5, 0.06, 0.05));
    let black = materials.add(Color::srgb(0.02, 0.02, 0.02));
    let tyre = meshes.add(Cylinder::new(car::WHEEL_RADIUS, 0.2));
    commands
        .spawn((Body, Transform::default(), Visibility::default()))
        .with_children(|body| {
            body.spawn((
                Mesh3d(meshes.add(Cuboid::new(1.7, 0.55, 4.2))),
                MeshMaterial3d(paint),
                Transform::from_xyz(0.0, 0.5, 0.0),
            ));
            body.spawn((
                Mesh3d(meshes.add(Cuboid::new(1.4, 0.5, 1.9))),
                MeshMaterial3d(black.clone()),
                Transform::from_xyz(0.0, 1.02, 0.2),
            ));
            for i in 0..4 {
                body.spawn((WheelOf(i), Transform::default(), Visibility::default()))
                    .with_child((
                        Mesh3d(tyre.clone()),
                        MeshMaterial3d(black.clone()),
                        Transform::from_rotation(Quat::from_rotation_z(
                            std::f32::consts::FRAC_PI_2,
                        )),
                    ));
            }
        });
}

fn place(
    drive: Res<Drive>,
    mut body: Single<&mut Transform, (With<Body>, Without<WheelOf>)>,
    mut wheels: Query<(&WheelOf, &mut Transform), Without<Body>>,
) {
    **body = drive.pose();
    for (which, mut transform) in &mut wheels {
        let wheel = drive.car.wheels[which.0];
        transform.translation = wheel.centre;
        transform.rotation =
            Quat::from_rotation_y(-wheel.steer) * Quat::from_rotation_x(-wheel.angle);
    }
}
