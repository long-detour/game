//! What the race track's buildings are made of: photographs of concrete and metal, painted in any
//! colour, and boards, wire and lamps. One material for all, so a stretch of them is one draw.

use super::starts_on;
use crate::{
    beside::asset,
    drive::Drive,
    look::{
        Lit, Live, leaves_out,
        photo::{
            self,
            later::{Picture, Stack},
        },
    },
    shot::Shot,
};
use bevy::{
    asset::embedded_asset,
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, Face, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};
use road::Way;

/// In the order of the pictures, as built.wesl has them too.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Stuff {
    #[default]
    Concrete,
    /// Smooth painted metal, and the steel of the rails.
    Sheet,
    /// Metal with ribs that run away from the road, or up a wall.
    Ribs,
    /// Slats, one above the other.
    Shutter,
    /// One of the eight boards: these, and the next four.
    Board,
    Net = 6,
    /// The three waves of a guard rail.
    Rail,
    /// From here on models bring their own places in their own pictures.
    Lorry,
    Motorhome,
    Props,
    Wood,
    /// It shines by itself.
    Lamp,
    Glass,
}

impl Stuff {
    /// Its picture is laid on by the metre, and not once over the whole face.
    pub fn repeats(self) -> bool {
        !matches!(
            self,
            Self::Board | Self::Lorry | Self::Motorhome | Self::Props | Self::Wood
        )
    }

    /// How many metres its picture shows.
    pub fn metres(self) -> f32 {
        match self {
            Self::Concrete => 2.7,
            Self::Sheet => 2.5,
            Self::Net => 1.0,
            _ => 2.0,
        }
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
#[bind_group_data(Open)]
pub struct Built {
    #[texture(0, dimension = "2d_array")]
    #[sampler(1)]
    photo: Handle<Image>,
    #[texture(2, dimension = "2d_array")]
    bumps: Handle<Image>,
    /// It's wire, which one looks through.
    open: bool,
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Open(bool);

impl From<&Built> for Open {
    fn from(built: &Built) -> Self {
        Self(built.open)
    }
}

impl Material for Built {
    fn vertex_shader() -> ShaderRef {
        "embedded://long_detour/track/built.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://long_detour/track/built.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        if self.open {
            AlphaMode::AlphaToCoverage
        } else {
            AlphaMode::Opaque
        }
    }
    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let open = key.bind_group_data.0;
        descriptor.primitive.cull_mode = (!open).then_some(Face::Back);
        Ok(())
    }
}

pub struct SurfacePlugin;

impl Plugin for SurfacePlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "built.wesl");
        app.add_plugins(MaterialPlugin::<Lit<Built>>::default())
            .add_systems(Startup, load)
            .add_systems(Update, come.run_if(resource_exists::<Waiting>));
    }
}

/// What's solid, and what one looks through.
#[derive(Resource)]
pub struct Surfaces {
    pub solid: Handle<Lit<Built>>,
    pub open: Handle<Lit<Built>>,
}

macro_rules! pictures {
    ($end:literal: $($name:literal)*) => {
        vec![$(Picture {
            name: concat!("track/", $name, $end),
            file: || asset!(concat!("track/", $name, $end)),
        }),*]
    };
}

fn photos() -> Vec<Picture> {
    pictures!(".webp": "concrete" "sheet" "ribs" "shutter" "boards0" "boards1" "net" "rail" "truck" "motorhome" "props" "wood")
}

fn bumps() -> Vec<Picture> {
    pictures!("_n.webp": "concrete" "sheet" "ribs" "shutter" "boards0" "boards1" "net" "rail" "smooth" "smooth" "smooth" "smooth")
}

/// How wide they are.
const PHOTOS: u32 = 1024;
const BUMPS: u32 = 512;
/// Until they're there, each has only its mean colour: so it looks right from the long road, which goes by
/// more than 300 m away. The tests say what the numbers have to be.
const FAR: [[u8; 4]; 12] = [
    [127, 127, 127, 255],
    [126, 126, 126, 255],
    [127, 127, 127, 255],
    [126, 126, 126, 255],
    [161, 139, 124, 255],
    [146, 113, 92, 255],
    [126, 126, 126, 77],
    [123, 123, 131, 255],
    [133, 119, 122, 255],
    [127, 130, 131, 255],
    [159, 155, 152, 255],
    [123, 113, 103, 255],
];
const FAR_BUMPS: [[u8; 4]; 12] = [
    [126, 126, 187, 255],
    [127, 127, 72, 255],
    [127, 127, 113, 255],
    [126, 128, 161, 255],
    [128, 127, 102, 255],
    [128, 127, 102, 255],
    [128, 128, 128, 255],
    [119, 134, 133, 255],
    [127, 128, 109, 255],
    [127, 128, 109, 255],
    [127, 128, 109, 255],
    [127, 128, 109, 255],
];

/// Whoever begins at the track, or takes a picture, has them from the start. On the long road they come
/// one by one: `come`.
fn load(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut surfaces: ResMut<Assets<Lit<Built>>>,
    (live, shot): (Res<Live>, Option<Res<Shot>>),
) {
    let now = (starts_on() != Way::Long || shot.is_some()) && !leaves_out("early");
    let [photo, bumps] =
        [(photos(), true, FAR), (bumps(), false, FAR_BUMPS)].map(|(pictures, srgb, far)| {
            images.add(if now {
                let files: Vec<_> = pictures.iter().map(|picture| (picture.file)()).collect();
                photo::layers(&files, srgb, false)
            } else {
                photo::blank(&far, srgb)
            })
        });
    let mut surface = |open| {
        let (photo, bumps) = (photo.clone(), bumps.clone());
        surfaces.add(live.lit(Built { photo, bumps, open }))
    };
    let (solid, open) = (surface(false), surface(true));
    commands.insert_resource(Surfaces { solid, open });
    if !now {
        commands.insert_resource(Waiting::default());
    }
}

/// Until all photographs are there: the stacks they come in, once they're asked for.
#[derive(Resource, Default)]
pub struct Waiting {
    stacks: Option<[Entity; 2]>,
    /// Seconds of driving, without those behind the loading page: there one frame may take them all.
    since: f32,
    /// For a jump to the track: all at once, in one long frame.
    pub hurries: bool,
}

/// In its first seconds the graphics card still has its hands full: nobody asks for more then.
const CALM: f32 = 8.0;

/// Asks for the photographs once somebody turns off towards the track, and shows them once all are there.
/// Whoever never does never has them on the graphics card.
fn come(
    mut commands: Commands,
    (mut waiting, time): (ResMut<Waiting>, Res<Time<Real>>),
    drive: Res<Drive>,
    mut stacks: Query<&mut Stack>,
    kept: Res<Surfaces>,
    mut images: ResMut<Assets<Image>>,
    mut surfaces: ResMut<Assets<Lit<Built>>>,
) {
    let Some(asked) = waiting.stacks else {
        waiting.since += time.delta_secs().min(0.05);
        let calm = waiting.since >= CALM;
        if !waiting.hurries && !(calm && drive.way != Way::Long) {
            return;
        }
        let photo = Stack::new(&mut images, photos(), PHOTOS, true);
        let bumps = Stack::new(&mut images, bumps(), BUMPS, false);
        waiting.stacks = Some([commands.spawn(photo).id(), commands.spawn(bumps).id()]);
        return;
    };
    let Ok([mut photo, mut bumps]) = stacks.get_many_mut(asked) else {
        return;
    };
    (photo.hurries, bumps.hurries) = (waiting.hurries, waiting.hurries);
    if !photo.whole() || !bumps.whole() {
        return;
    }
    for surface in [&kept.solid, &kept.open] {
        if let Some(mut surface) = surfaces.get_mut(surface) {
            surface.base.photo = photo.image.clone();
            surface.base.bumps = bumps.image.clone();
        }
    }
    for stack in asked {
        commands.entity(stack).despawn();
    }
    commands.remove_resource::<Waiting>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_afar_each_has_its_mean_colour() {
        for (pictures, srgb, far) in [(photos(), true, FAR), (bumps(), false, FAR_BUMPS)] {
            // Of light, as the small copies are, not of its square root.
            let mean = |data: &[u8], c: usize| {
                let light = srgb && c < 3;
                let all = data.iter().skip(c).step_by(4).map(|&v| f64::from(v));
                let sum: f64 = all.map(|v| if light { v * v } else { v }).sum();
                let mean = sum / (data.len() / 4) as f64;
                if light { mean.sqrt() as u8 } else { mean as u8 }
            };
            let means: Vec<[u8; 4]> = pictures
                .iter()
                .map(|picture| {
                    let (_, _, data) = photo::unpack((picture.file)());
                    std::array::from_fn(|c| mean(&data, c))
                })
                .collect();
            println!("means {means:?}");
            for (mean, far) in means.iter().flatten().zip(far.iter().flatten()) {
                assert!(mean.abs_diff(*far) < 4, "{means:?}");
            }
        }
    }

    #[test]
    fn every_photograph_is_as_wide_as_its_stack() {
        for (pictures, size) in [(photos(), PHOTOS), (bumps(), BUMPS)] {
            for picture in pictures {
                let (w, h, _) = photo::unpack((picture.file)());
                assert_eq!((w, h), (size, size), "{}", picture.name);
            }
        }
    }
}
