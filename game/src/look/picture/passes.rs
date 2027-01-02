//! The passes, one after the other, and the pictures between them. `halve`, `shade` and `soften` work at half
//! the width and height; `finish` puts the shade on the picture and does all the rest.

use super::Picture;
use bevy::{
    camera::MainPassResolutionOverride,
    core_pipeline::{
        FullscreenShader,
        schedule::{Core3d, Core3dSystems},
    },
    image::ToExtents,
    prelude::*,
    render::{
        Render, RenderApp, RenderStartup, RenderSystems,
        camera::ExtractedCamera,
        extract_component::{
            ComponentUniforms, DynamicUniformIndex, ExtractComponentPlugin, UniformComponentPlugin,
        },
        render_resource::{
            binding_types::{
                sampler, texture_2d, texture_depth_2d, texture_depth_2d_multisampled,
                uniform_buffer,
            },
            *,
        },
        renderer::{RenderContext, RenderDevice, ViewQuery},
        texture::{CachedTexture, TextureCache},
        view::{ExtractedView, Msaa, ViewDepthStencilTexture, ViewTarget, prepare_view_uniforms},
    },
};

pub struct PassesPlugin;

impl Plugin for PassesPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            ExtractComponentPlugin::<Picture>::default(),
            UniformComponentPlugin::<Picture>::default(),
        ));
        let Some(app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };
        app.init_resource::<SpecializedRenderPipelines<Darkroom>>()
            .add_systems(RenderStartup, set_up)
            .add_systems(
                Render,
                (
                    shrink
                        .in_set(RenderSystems::PrepareViews)
                        .before(prepare_view_uniforms),
                    choose.in_set(RenderSystems::Prepare),
                    lay_out.in_set(RenderSystems::PrepareResources),
                ),
            )
            // Before the sun's shafts and the glow of bright things.
            .add_systems(Core3d, draw.in_set(Core3dSystems::EarlyPostProcess));
    }
}

/// How open to the light each place is, how far off it is, and whether it's your car.
const SHADE: TextureFormat = TextureFormat::Rgba16Float;
const PASSES: [&str; 4] = ["halve", "shade", "soften", "finish"];

#[derive(Resource)]
struct Darkroom {
    /// For a depth with one sample per pixel, and with several.
    layouts: [BindGroupLayoutDescriptor; 2],
    sampler: Sampler,
    corners: FullscreenShader,
    shader: Handle<Shader>,
}

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
struct Step {
    pass: usize,
    samples: bool,
    format: TextureFormat,
}

#[derive(Component)]
struct Steps([CachedRenderPipelineId; 4]);

#[derive(Component)]
struct Shades([CachedTexture; 2]);

fn set_up(
    mut commands: Commands,
    device: Res<RenderDevice>,
    corners: Res<FullscreenShader>,
    assets: Res<AssetServer>,
) {
    let layout = |depth: BindGroupLayoutEntryBuilder| {
        let picture = || texture_2d(TextureSampleType::Float { filterable: true });
        BindGroupLayoutDescriptor::new(
            "picture",
            &BindGroupLayoutEntries::sequential(
                ShaderStages::FRAGMENT,
                (
                    picture(),
                    picture(),
                    sampler(SamplerBindingType::Filtering),
                    depth,
                    uniform_buffer::<Picture>(true),
                ),
            ),
        )
    };
    commands.insert_resource(Darkroom {
        layouts: [
            layout(texture_depth_2d()),
            layout(texture_depth_2d_multisampled()),
        ],
        sampler: device.create_sampler(&SamplerDescriptor {
            label: Some("picture"),
            min_filter: FilterMode::Linear,
            mag_filter: FilterMode::Linear,
            ..default()
        }),
        corners: corners.clone(),
        shader: assets.load("embedded://long_detour/look/picture.wesl"),
    });
}

impl SpecializedRenderPipeline for Darkroom {
    type Key = Step;

    fn specialize(&self, step: Step) -> RenderPipelineDescriptor {
        let name = PASSES[step.pass];
        let mut shader_defs = vec![];
        if step.samples {
            shader_defs.push("MULTISAMPLED".into());
        }
        RenderPipelineDescriptor {
            label: Some(name.into()),
            layout: vec![self.layouts[usize::from(step.samples)].clone()],
            vertex: self.corners.to_vertex_state(),
            fragment: Some(FragmentState {
                shader: self.shader.clone(),
                shader_defs,
                entry_point: Some(name.into()),
                targets: vec![Some(ColorTargetState {
                    format: step.format,
                    blend: None,
                    write_mask: ColorWrites::ALL,
                })],
                ..default()
            }),
            ..default()
        }
    }
}

/// The scene is drawn into the top left part of the picture's textures, and `finish` fills them.
/// Without them (the graphics on `Low`) it has to be the whole.
fn shrink(
    mut commands: Commands,
    views: Query<(Entity, &Picture)>,
    left: Query<Entity, (With<MainPassResolutionOverride>, Without<Picture>)>,
) {
    for entity in &left {
        commands
            .entity(entity)
            .remove::<MainPassResolutionOverride>();
    }
    for (entity, picture) in &views {
        let mut view = commands.entity(entity);
        if picture.scene.x < 1.0 {
            view.insert(MainPassResolutionOverride(picture.scene.zw().as_uvec2()));
        } else {
            view.remove::<MainPassResolutionOverride>();
        }
    }
}

fn choose(
    mut commands: Commands,
    cache: Res<PipelineCache>,
    mut pipelines: ResMut<SpecializedRenderPipelines<Darkroom>>,
    darkroom: Res<Darkroom>,
    views: Query<(Entity, &ExtractedView, &Msaa), With<Picture>>,
) {
    for (entity, view, msaa) in &views {
        let steps = std::array::from_fn(|pass| {
            let step = Step {
                pass,
                samples: msaa.samples() > 1,
                format: if pass < 3 { SHADE } else { view.target_format },
            };
            pipelines.specialize(&cache, &darkroom, step)
        });
        commands.entity(entity).insert(Steps(steps));
    }
}

fn lay_out(
    mut commands: Commands,
    mut textures: ResMut<TextureCache>,
    device: Res<RenderDevice>,
    views: Query<(Entity, &Picture), With<ExtractedCamera>>,
) {
    for (entity, picture) in &views {
        let size = picture.scene.zw().as_uvec2().max(UVec2::ONE);
        let shades = ["shade", "smooth shade"].map(|label| {
            let descriptor = TextureDescriptor {
                label: Some(label),
                size: size.map(|side| side.div_ceil(2)).to_extents(),
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format: SHADE,
                usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            };
            textures.get(&device, descriptor)
        });
        commands.entity(entity).insert(Shades(shades));
    }
}

/// Only with a `Picture`. When somebody goes to `Low` it's taken away, but what's made from it here stays
/// on the view, and the engine fills its numbers with zeros: everything would be black.
fn draw(
    view: ViewQuery<
        (
            &ViewTarget,
            &ViewDepthStencilTexture,
            &Shades,
            &Steps,
            &DynamicUniformIndex<Picture>,
            &Msaa,
        ),
        With<Picture>,
    >,
    (darkroom, cache): (Res<Darkroom>, Res<PipelineCache>),
    uniforms: Res<ComponentUniforms<Picture>>,
    mut ctx: RenderContext,
) {
    let (target, depth, Shades([rough, smooth]), steps, index, msaa) = view.into_inner();
    let views = depth.attachment.depth_stencil_views();
    let (Some(depth), Some(uniforms)) = (views.depth_only_view(), uniforms.binding()) else {
        return;
    };
    let ready = steps.0.map(|id| cache.get_render_pipeline(id));
    let [Some(a), Some(b), Some(c), Some(d)] = ready else {
        return;
    };
    let layout = cache.get_bind_group_layout(&darkroom.layouts[usize::from(msaa.samples() > 1)]);
    let (rough, smooth) = (&rough.default_view, &smooth.default_view);
    let mut pass = |pipeline: &RenderPipeline, from: &TextureView, shade: &TextureView, to| {
        let entries =
            BindGroupEntries::sequential((from, shade, &darkroom.sampler, depth, uniforms.clone()));
        let group = ctx
            .render_device()
            .create_bind_group("picture", &layout, &entries);
        let encoder = ctx.command_encoder();
        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some("picture"),
            color_attachments: &[Some(RenderPassColorAttachment {
                view: to,
                depth_slice: None,
                resolve_target: None,
                ops: Operations::default(),
            })],
            ..default()
        });
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &group, &[index.index()]);
        pass.draw(0..3, 0..1);
    };
    let picture = target.post_process_write();
    pass(a, picture.source, rough, smooth);
    pass(b, picture.source, smooth, rough);
    pass(c, picture.source, rough, smooth);
    pass(d, picture.source, smooth, picture.destination);
}
