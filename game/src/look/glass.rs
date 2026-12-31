//! The windows of cars. They bend with the rest, and crack: `glass.wesl` works out how badly from
//! what each car sends already, so a crack costs nothing until there is one. In the rain drops land
//! on them, and two wipers clear the windscreen.

use super::{Bends, Weather, WeatherSet};
use crate::{drive::Drive, sound::Around};
use bevy::{
    asset::embedded_asset,
    ecs::system::SystemParamItem,
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::{
        render_resource::{
            AsBindGroup, AsBindGroupError, BindGroupBuilder, BindGroupLayout, BindGroupLayoutEntry,
            ShaderStages,
        },
        renderer::{RenderDevice, RenderQueue},
    },
    shader::ShaderRef,
};

pub type GlassMaterial = ExtendedMaterial<StandardMaterial, Cracks>;

#[derive(Asset, TypePath, Clone)]
pub struct Cracks(Bends);

pub struct GlassPlugin;

impl Plugin for GlassPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "glass.wesl");
        app.add_plugins(MaterialPlugin::<GlassMaterial>::default())
            .init_resource::<Wipers>()
            .add_systems(PostUpdate, wipe.after(WeatherSet));
    }
}

/// Seconds for a wiper to go up and come back.
const SWEEP: f32 = 1.3;

#[derive(Resource)]
struct Wipers {
    /// Counted in sweeps: 0 to 1 is one, up and back; after that they rest.
    at: f32,
    /// When the next one starts, in rain.
    next: f32,
    /// How wet the glass is, 0 to 1. It dries slower than it gets wet.
    wet: f32,
    /// How far the wind has driven the drops up the glass, metres.
    driven: f32,
}

/// At rest.
impl Default for Wipers {
    fn default() -> Self {
        Self {
            at: 99.0,
            next: 1.0,
            wet: 0.0,
            driven: 0.0,
        }
    }
}

impl Wipers {
    fn step(&mut self, rain: f32, speed: f32, dt: f32) {
        let soon = if rain > self.wet { 1.5 } else { 12.0 };
        self.wet += (rain - self.wet) * (dt / soon).min(1.0);
        if rain < 0.01 && self.wet < 0.02 {
            self.wet = 0.0;
        }
        self.driven = (self.driven + (speed - 7.0).max(0.0) * 0.012 * dt) % 1000.0;
        self.at = (self.at + dt / SWEEP).min(99.0);
        if self.at >= self.next.max(1.0) && self.wet > 0.05 {
            // Up again: soon in heavy rain, now and then in light rain.
            self.at = 0.0;
            self.next = 1.15 + 2.5 * (1.0 - self.wet);
        }
    }
}

fn wipe(
    (weather, drive, time): (Res<Weather>, Res<Drive>, Res<Time>),
    (bends, queue): (Res<Bends>, Res<RenderQueue>),
    (mut wipers, mut around): (ResMut<Wipers>, ResMut<Around>),
    mut sent: Local<Option<Vec4>>,
) {
    wipers.step(
        weather.wet,
        drive.car.vel.length(),
        time.delta_secs().min(0.1),
    );
    around.now.wiper = wipers.at;
    // Dry, and the wipers at rest: nothing changes.
    let now = if wipers.wet == 0.0 && wipers.at >= 1.0 {
        Vec4::new(99.0, 0.0, 0.0, 1.0)
    } else {
        Vec4::new(wipers.at, wipers.wet, wipers.driven, wipers.next.max(1.0))
    };
    if *sent != Some(now) {
        *sent = Some(now);
        bends.wet(&queue, now);
    }
}

impl Cracks {
    pub fn on(bends: &Bends, base: StandardMaterial) -> GlassMaterial {
        ExtendedMaterial {
            base,
            extension: Self(bends.clone()),
        }
    }
}

impl MaterialExtension for Cracks {
    fn vertex_shader() -> ShaderRef {
        "embedded://long_detour/look/glass.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://long_detour/look/glass.wesl".into()
    }
}

/// The same buffer as for the metal.
impl AsBindGroup for Cracks {
    type Data = ();
    type Param = ();

    fn label() -> &'static str {
        "cracks"
    }

    fn bind_group_data(&self) {}

    fn build_bind_group(
        &self,
        layout: &BindGroupLayout,
        device: &RenderDevice,
        param: &mut SystemParamItem<'_, '_, ()>,
        bindless: bool,
        output: &mut BindGroupBuilder,
    ) -> Result<(), AsBindGroupError> {
        self.0
            .build_bind_group(layout, device, param, bindless, output)
    }

    fn bind_group_layout_entries(
        device: &RenderDevice,
        bindless: bool,
    ) -> Vec<BindGroupLayoutEntry> {
        let mut entries = Bends::bind_group_layout_entries(device, bindless);
        for entry in &mut entries {
            entry.visibility = ShaderStages::VERTEX_FRAGMENT;
        }
        entries
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How often they go up in a minute.
    fn sweeps(rain: f32) -> usize {
        let mut wipers = Wipers::default();
        let mut count = 0;
        for _ in 0..3600 {
            let before = wipers.at;
            wipers.step(rain, 20.0, 1.0 / 60.0);
            count += usize::from(wipers.at < before);
        }
        count
    }

    #[test]
    fn wipers_go_with_the_rain() {
        assert_eq!(sweeps(0.0), 0);
        let (light, heavy) = (sweeps(0.3), sweeps(1.0));
        assert!((12..25).contains(&light), "{light}");
        assert!((35..45).contains(&heavy), "{heavy}");
    }

    #[test]
    fn they_finish_their_sweep_and_the_glass_dries() {
        let mut wipers = Wipers::default();
        (0..300).for_each(|_| wipers.step(1.0, 20.0, 1.0 / 60.0));
        assert!(wipers.wet > 0.9);
        (0..6000).for_each(|_| wipers.step(0.0, 20.0, 1.0 / 60.0));
        assert!(wipers.wet == 0.0 && wipers.at > 1.0);
    }
}
