//! Placeholder for silver-cocoa-53's road and land: plain coloured ribbons.

use crate::world::TheRoad;
use bevy::{asset::RenderAssetUsages, mesh::PrimitiveTopology, prelude::*};

pub struct GroundPlugin;

impl Plugin for GroundPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn);
    }
}

fn spawn(
    mut commands: Commands,
    road: Res<TheRoad>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut strip = |from: f32, to: f32, lift: f32, colour: Color| {
        let (mut positions, mut normals) = (Vec::new(), Vec::new());
        let mut s = 0.0;
        while s < 3200.0 {
            let f = road.0.at(s);
            for lateral in [from, to] {
                positions.push(f.pos + f.right * lateral + f.up * lift);
                normals.push(f.up);
            }
            s += 2.0;
        }
        let mesh = Mesh::new(
            PrimitiveTopology::TriangleStrip,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
        commands.spawn((
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: colour,
                perceptual_roughness: 0.9,
                cull_mode: None,
                ..default()
            })),
        ));
    };
    strip(-30.0, 30.0, -0.08, Color::srgb(0.35, 0.36, 0.18));
    strip(-4.6, 4.6, -0.02, Color::srgb(0.45, 0.40, 0.33));
    strip(-3.6, 3.6, 0.0, Color::srgb(0.13, 0.13, 0.14));
    strip(-0.06, 0.06, 0.01, Color::srgb(0.9, 0.75, 0.3));
}
