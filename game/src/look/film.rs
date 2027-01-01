//! The wet road mirrors what's round it, in the settings that have `Has::wet_mirrors`: a film of water
//! over each stretch of road (`film.wesl`), drawn after everything else, and only while it's wet.

use super::{
    NOT_MIRRORED,
    ground::Slabs,
    weather::{Lit, Live, Weather},
};
use crate::{
    camera::MainCamera,
    early::{Early, Turn},
    quality::Quality,
};
use bevy::{
    asset::embedded_asset,
    camera::visibility::RenderLayers,
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey, ScreenSpaceTransmission},
    prelude::*,
    render::render_resource::{
        AsBindGroup, BlendState, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::{ShaderRef, load_shader_library},
};

pub struct FilmPlugin;

impl Plugin for FilmPlugin {
    fn build(&self, app: &mut App) {
        load_shader_library!(app, "screen.wesl");
        embedded_asset!(app, "film.wesl");
        app.add_plugins(MaterialPlugin::<Lit<Film>>::default())
            .add_systems(Startup, load)
            .add_systems(
                Update,
                (copy.run_if(resource_changed::<Quality>), wet).chain(),
            );
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct Film {}

impl Material for Film {
    fn fragment_shader() -> ShaderRef {
        "embedded://long_detour/look/film.wesl".into()
    }
    fn reads_view_transmission_texture(&self) -> bool {
        true
    }
    fn enable_shadows() -> bool {
        false
    }
    fn enable_prepass() -> bool {
        false
    }
    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let targets = descriptor.fragment.iter_mut();
        for target in targets.flat_map(|fragment| fragment.targets.iter_mut().flatten()) {
            target.blend = Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING);
        }
        if let Some(depth) = &mut descriptor.depth_stencil {
            depth.depth_write_enabled = Some(false);
        }
        Ok(())
    }
}

#[derive(Resource)]
struct Water(Handle<Lit<Film>>);

/// One stretch of it.
#[derive(Component)]
struct Wet;

/// Farther ahead a mirror image is finer than a pixel, metres.
const SEEN: f32 = 260.0;

fn load(mut commands: Commands, mut films: ResMut<Assets<Lit<Film>>>, live: Res<Live>) {
    commands.insert_resource(Water(films.add(live.lit(Film {}))));
}

/// Whoever mirrors needs copies of the picture and of its depth. Without them, what reads them is
/// drawn like everything else.
fn copy(
    mut commands: Commands,
    quality: Res<Quality>,
    camera: Single<Entity, With<MainCamera>>,
    films: Query<Entity, With<Wet>>,
) {
    let mut camera = commands.entity(*camera);
    if quality.has().wet_mirrors {
        camera.insert(ScreenSpaceTransmission {
            depth: true,
            ..default()
        });
    } else {
        camera.remove::<ScreenSpaceTransmission>();
        for film in &films {
            commands.entity(film).despawn();
        }
    }
}

/// Lays a film over each stretch of road, and shows those that are near while it's wet.
fn wet(
    mut commands: Commands,
    (quality, weather, water): (Res<Quality>, Res<Weather>, Res<Water>),
    slabs: Res<Slabs>,
    camera: Single<&Transform, With<MainCamera>>,
    strips: Query<(Entity, &Mesh3d, &Transform, Option<&Children>), Without<Wet>>,
    mut films: Query<&mut Visibility, With<Wet>>,
    early: Early,
) {
    if !quality.has().wet_mirrors {
        return;
    }
    let wet = weather.wet > 0.01 || early.getting_ready(Turn::WetRoad);
    // The road is the first thing in each slab.
    let roads = slabs.built.values().filter_map(|slab| slab.first());
    for (strip, mesh, at, films_) in strips.iter_many(roads).flatten() {
        let film = films_.and_then(|on| on.iter().find(|film| films.contains(*film)));
        let Some(mut seen) = film.and_then(|film| films.get_mut(film).ok()) else {
            commands.entity(strip).with_child((
                Wet,
                mesh.clone(),
                MeshMaterial3d(water.0.clone()),
                Transform::default(),
                Visibility::Hidden,
                // The lake's camera has no copy of the depth.
                RenderLayers::layer(NOT_MIRRORED),
                NotShadowCaster,
                NotShadowReceiver,
            ));
            continue;
        };
        let near = (at.translation.z - camera.translation.z).abs() < SEEN;
        seen.set_if_neq(if wet && near {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}
