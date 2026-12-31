//! The sun, the sky, the haze, and how the camera turns light into a picture.

use super::{
    photo,
    weather::{Lit, Live},
};
use crate::camera::MainCamera;
use bevy::{
    asset::embedded_asset,
    camera::{Hdr, visibility::NoFrustumCulling},
    core_pipeline::tonemapping::Tonemapping,
    light::{
        CascadeShadowConfigBuilder, DirectionalLightShadowMap, NotShadowCaster, NotShadowReceiver,
        ShadowFilteringMethod,
    },
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    post_process::{bloom::Bloom, light_shafts::LightShafts},
    prelude::*,
    render::{
        render_resource::{AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError},
        view::ColorGrading,
    },
    shader::ShaderRef,
};

/// From the ground to the sun, the same in every mile: 9 degrees up, 35 to the left of -Z. It's
/// where the photographed sun is, so `tools/sky.py` and `light.wesl` have it too.
pub fn sun_direction() -> Vec3 {
    Vec3::new(-0.56651, 0.15643, -0.80907)
}

/// Times this, 1.0 in `light.wesl` is the candela and lux that Bevy's own materials use.
pub const UNIT: f32 = 800.0;

pub struct SkyPlugin;

impl Plugin for SkyPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "sky.wesl");
        app.init_resource::<SkyPhoto>()
            .add_plugins(MaterialPlugin::<Lit<SkyMaterial>>::default())
            .insert_resource(ClearColor(Color::srgb(0.80, 0.66, 0.54)))
            // Everything that isn't the sun's comes from the sky's cube maps.
            .insert_resource(GlobalAmbientLight::NONE)
            .insert_resource(DirectionalLightShadowMap {
                size: if super::leaves_out("map2048") {
                    2048
                } else {
                    4096
                },
            })
            .add_systems(Startup, (spawn_sun, spawn_dome, dress_camera))
            .add_systems(
                PostUpdate,
                follow_camera.before(TransformSystems::Propagate),
            );
    }
}

fn spawn_sun(mut commands: Commands) {
    commands.spawn((
        DirectionalLight {
            color: Color::linear_rgb(1.0, 0.57, 0.24),
            illuminance: 8.6 * UNIT,
            shadow_maps_enabled: !super::leaves_out("noshadow"),
            shadow_depth_bias: 0.04,
            shadow_normal_bias: 1.2,
            ..default()
        },
        // WebGL 2 has one map, so everywhere has one, and pictures show what the browser does.
        // `SHADOWS_END` in light.wesl is where the baked shadows take over.
        CascadeShadowConfigBuilder {
            num_cascades: 1,
            maximum_distance: 80.0,
            ..default()
        }
        .build(),
        Transform::default().looking_to(-sun_direction(), Vec3::Y),
    ));
}

fn dress_camera(
    mut commands: Commands,
    camera: Single<Entity, With<MainCamera>>,
    mut images: ResMut<Assets<Image>>,
) {
    let mut grading = ColorGrading::default();
    grading.global.exposure = 0.0;
    grading.global.post_saturation = 1.08;

    commands.entity(*camera).insert((
        Hdr,
        // One look at the shadow map per pixel. The others take nine.
        ShadowFilteringMethod::Hardware2x2,
        Tonemapping::TonyMcMapface,
        grading,
        Bloom {
            intensity: 0.10,
            ..Bloom::NATURAL
        },
        // From our own Bevy.
        LightShafts {
            direction_to_light: sun_direction(),
            intensity: 1.6,
            tint: Color::linear_rgb(1.0, 0.80, 0.55),
            threshold: 3.0,
            source_radius: 0.35,
            length: 0.6,
            ..default()
        },
        // For what Bevy's own materials draw: the same haze as `hazed` in light.wesl, near enough.
        DistanceFog {
            color: Color::linear_rgb(0.33 * 0.8, 0.31 * 0.8, 0.34 * 0.8),
            directional_light_color: Color::linear_rgba(1.0, 0.75, 0.5, 0.12),
            directional_light_exponent: 6.0,
            falloff: FogFalloff::Exponential { density: 0.0010 },
        },
        EnvironmentMapLight {
            diffuse_map: images.add(photo::cube(
                include_bytes!("../../assets/sky_diffuse.bin"),
                8,
                1,
            )),
            specular_map: images.add(photo::cube(
                include_bytes!("../../assets/sky_specular.bin"),
                64,
                7,
            )),
            intensity: UNIT,
            ..default()
        },
    ));
    let mut camera = commands.entity(*camera);
    if super::leaves_out("noshafts") {
        camera.remove::<LightShafts>();
    }
    if super::leaves_out("nobloom") {
        camera.remove::<Bloom>();
    }
    if super::leaves_out("nomsaa") {
        camera.insert(Msaa::Off);
    }
}

/// The sky's photograph: the dome shows it and the water mirrors it.
#[derive(Resource)]
pub struct SkyPhoto(pub Handle<Image>);

impl FromWorld for SkyPhoto {
    fn from_world(world: &mut World) -> Self {
        let photo = photo::plain(include_bytes!("../../assets/sky.webp"));
        Self(world.resource_mut::<Assets<Image>>().add(photo))
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct SkyMaterial {
    #[texture(0)]
    #[sampler(1)]
    photo: Handle<Image>,
}

impl Material for SkyMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://long_road/look/sky.wesl".into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // Seen from inside.
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

#[derive(Component)]
struct Dome;

fn spawn_dome(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<Lit<SkyMaterial>>>,
    photo: Res<SkyPhoto>,
    live: Res<Live>,
) {
    commands.spawn((
        Dome,
        Mesh3d(meshes.add(Sphere::new(5000.0).mesh().uv(32, 16))),
        MeshMaterial3d(materials.add(live.lit(SkyMaterial {
            photo: photo.0.clone(),
        }))),
        NoFrustumCulling,
        NotShadowCaster,
        NotShadowReceiver,
    ));
}

fn follow_camera(
    camera: Single<&Transform, (With<MainCamera>, Without<Dome>)>,
    mut dome: Single<&mut Transform, With<Dome>>,
) {
    dome.translation = camera.translation;
}
