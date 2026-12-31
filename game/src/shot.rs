//! Takes a picture without a window: `--screenshot out.png [--at S] [--cam x,y,z,yaw,pitch |
//! --orbit yaw,pitch,distance] [--size WxH] [--frames N]`. It draws to an image, so it needs no screen, and a software Vulkan
//! driver (Mesa's lavapipe) is enough. The autopilot drives while the frames pass.

use crate::{
    camera::{Fixed, MainCamera},
    drive::{Drive, DriveSet},
    look::{Weather, WeatherSet},
    traffic::Others,
};
use bevy::{
    camera::RenderTarget,
    prelude::*,
    render::{
        render_resource::TextureFormat,
        view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk},
    },
    time::TimeUpdateStrategy,
};
use std::time::Duration;

#[derive(Resource, Clone)]
pub struct Shot {
    /// Where the picture goes, or the name of what's watched for flashes.
    pub path: String,
    /// Metres along the road where the car starts.
    pub at: f32,
    /// Its speed there, m/s.
    pub speed: f32,
    /// The car is thrown into a slide.
    pub slide: bool,
    /// Metres to the first car in front; the first that comes towards you is twice as far.
    pub others: f32,
    /// What the first two look like, see `traffic::Other::looks`.
    pub looks: Option<u32>,
    /// `orbit` goes round this one of the others: 1 is the first.
    whom: usize,
    /// Something hits the car: where across and along it, and how fast.
    pub knock: Option<car::Knock>,
    /// What the light is like, if not what the game would make of it.
    pub weather: Option<Weather>,
    /// Instead of taking a picture at the end, looks at every one of them for flashes, with the
    /// road's own time of day.
    pub watch: bool,
    /// P is pressed on the third frame.
    photo: bool,
    /// With the speed and the key hints.
    hud: bool,
    /// Seen from the bonnet.
    pub bonnet: bool,
    camera: Option<Transform>,
    /// A camera that looks at the car: degrees round it (0 is behind), degrees up, metres away.
    orbit: Option<Vec3>,
    pub size: UVec2,
    pub frames: u32,
}

impl Shot {
    pub fn from_args() -> Option<Self> {
        let args: Vec<String> = std::env::args().skip(1).collect();
        if args.is_empty() {
            return None;
        }
        let mut shot = Shot {
            path: String::new(),
            at: 100.0,
            speed: 22.0,
            slide: false,
            others: 150.0,
            looks: None,
            whom: 0,
            knock: None,
            weather: None,
            watch: false,
            photo: false,
            hud: false,
            bonnet: false,
            camera: None,
            orbit: None,
            size: UVec2::new(1280, 720),
            frames: 30,
        };
        let mut args = args.into_iter();
        while let Some(flag) = args.next() {
            let value = args.next().unwrap_or_else(|| usage());
            match flag.as_str() {
                "--screenshot" => shot.path = value,
                "--at" => shot.at = value.parse().unwrap_or_else(|_| usage()),
                "--bonnet" => shot.bonnet = value == "yes",
                "--hud" => shot.hud = value == "yes",
                "--photo" => shot.photo = value == "yes",
                "--flashes" => shot.watch = value == "yes",
                "--others" => shot.others = value.parse().unwrap_or_else(|_| usage()),
                "--knock" => {
                    let n: Vec<f32> = value.split(',').filter_map(|n| n.parse().ok()).collect();
                    let [x, z, speed] = n[..] else { usage() };
                    let push = if z.abs() > 1.7 {
                        Vec3::Z * -z.signum()
                    } else {
                        Vec3::X * -x.signum()
                    };
                    let at = Vec3::new(x, 0.5, z);
                    shot.knock = Some(car::Knock { at, push, speed });
                }
                "--looks" => shot.looks = value.parse().ok(),
                "--whom" => shot.whom = value.parse().unwrap_or_else(|_| usage()),
                "--slide" => shot.slide = value == "yes",
                "--weather" => {
                    let n: Vec<f32> = value.split(',').filter_map(|n| n.parse().ok()).collect();
                    let [night, cloud, wet, flash] = n[..] else {
                        usage()
                    };
                    shot.weather = Some(Weather {
                        night,
                        cloud,
                        wet,
                        flash,
                    });
                }
                "--speed" => shot.speed = value.parse().unwrap_or_else(|_| usage()),
                "--cam" => {
                    let n: Vec<f32> = value.split(',').filter_map(|n| n.parse().ok()).collect();
                    let [x, y, z, yaw, pitch] = n[..] else {
                        usage()
                    };
                    shot.camera = Some(Transform::from_xyz(x, y, z).with_rotation(
                        Quat::from_euler(EulerRot::YXZ, yaw.to_radians(), pitch.to_radians(), 0.0),
                    ));
                }
                "--orbit" => {
                    let n: Vec<f32> = value.split(',').filter_map(|n| n.parse().ok()).collect();
                    let [yaw, pitch, far] = n[..] else { usage() };
                    shot.orbit = Some(Vec3::new(yaw.to_radians(), pitch.to_radians(), far));
                }
                "--size" => {
                    let (w, h) = value.split_once('x').unwrap_or_else(|| usage());
                    let number = |n: &str| n.parse().unwrap_or_else(|_| usage());
                    shot.size = UVec2::new(number(w), number(h));
                }
                "--frames" => shot.frames = value.parse().unwrap_or_else(|_| usage()),
                _ => usage(),
            }
        }
        if shot.path.is_empty() {
            usage();
        }
        Some(shot)
    }
}

fn usage() -> ! {
    eprintln!(
        "long-road                         drive, in a window\n\
         long-road --screenshot out.png    take a picture, with no screen needed\n\
         \x20   --at S                      the car starts S metres along the road, 100 if left out\n\
         \x20   --speed V                   at V m/s, 22 if left out\n\
         \x20   --bonnet yes                 seen from the bonnet\n\
         \x20   --hud yes                   with the speed and the keys on it\n\
         \x20   --photo yes                 in photo mode\n\
         \x20   --others M                  metres to the first car in front\n\
         \x20   --knock x,z,V               dents it there as a knock at V m/s would\n\
         \x20   --looks N                   what the first two look like; 0 to 5 are campers\n\
         \x20   --whom N                    --orbit looks at the Nth of the others\n\
         \x20   --slide yes                 throws it into a slide\n\
         \x20   --weather n,c,w,f           night, cloud, wet and lightning, each 0 to 1\n\
         \x20   --cam x,y,z,yaw,pitch       a camera that stays put; yaw 0 looks along -Z\n\
         \x20   --orbit yaw,pitch,distance  looks at the car; yaw 0 is from behind, 90 from its right\n\
         \x20   --flashes yes               no picture, but looks for flashes: see tools/flashes.sh\n\
         \x20   --size WxH                  1280x720 if left out\n\
         \x20   --frames N                  frames of 1/30 s to run first, 30 if left out"
    );
    std::process::exit(2)
}

pub struct ShotPlugin(pub Shot);

impl Plugin for ShotPlugin {
    fn build(&self, app: &mut App) {
        #[cfg(not(target_arch = "wasm32"))]
        if self.0.watch {
            app.add_plugins(crate::flashes::FlashesPlugin);
        }
        app.insert_resource(self.0.clone())
            // The same time passes every run, so the same command gives the same picture.
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                33,
            )))
            .add_systems(Startup, aim)
            .add_systems(Update, orbit.after(DriveSet))
            .add_systems(Update, capture.run_if(|shot: Res<Shot>| !shot.watch))
            .add_systems(PreUpdate, press.after(bevy::input::InputSystems))
            // Last, over whatever the game has set.
            .add_systems(PostUpdate, weather.before(WeatherSet));
    }
}

fn press(shot: Res<Shot>, mut keys: ResMut<ButtonInput<KeyCode>>, mut frame: Local<u32>) {
    *frame += 1;
    if shot.photo && *frame == 3 {
        keys.press(KeyCode::KeyP);
    } else {
        keys.release(KeyCode::KeyP);
    }
}

fn weather(shot: Res<Shot>, mut now: ResMut<Weather>) {
    if let Some(weather) = shot.weather {
        *now = weather;
    }
}

fn orbit(
    shot: Res<Shot>,
    others: Res<Others>,
    drive: Res<Drive>,
    mut camera: Single<(&mut Transform, &mut Projection), With<MainCamera>>,
) {
    let Some(Vec3 {
        x: yaw,
        y: pitch,
        z: far,
    }) = shot.orbit
    else {
        return;
    };
    let turn = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-pitch);
    let car = match shot
        .whom
        .checked_sub(1)
        .and_then(|i| others.0.others.get(i))
    {
        Some(other) => drive.between(&other.before, &other.car),
        None => drive.pose(),
    };
    let from = car.transform_point(Vec3::Y * 0.62 + turn * Vec3::Z * far);
    *camera.0 =
        Transform::from_translation(from).looking_at(car.transform_point(Vec3::Y * 0.62), Vec3::Y);
    if let Projection::Perspective(lens) = &mut *camera.1 {
        lens.fov = 32f32.to_radians();
    }
}

#[derive(Resource)]
pub struct Target(pub Handle<Image>);

fn aim(
    mut commands: Commands,
    shot: Res<Shot>,
    mut images: ResMut<Assets<Image>>,
    mut camera: Single<(Entity, &mut Transform), With<MainCamera>>,
) {
    let image = images.add(Image::new_target_texture(
        shot.size.x,
        shot.size.y,
        TextureFormat::Rgba8UnormSrgb,
        None,
    ));
    if let Some(fixed) = shot.camera.or(shot.orbit.map(|_| Transform::default())) {
        *camera.1 = fixed;
        commands.entity(camera.0).insert(Fixed);
    }
    if shot.hud {
        commands.entity(camera.0).insert(IsDefaultUiCamera);
    }
    commands
        .entity(camera.0)
        .insert(RenderTarget::Image(image.clone().into()));
    commands.insert_resource(Target(image));
}

fn capture(mut commands: Commands, shot: Res<Shot>, target: Res<Target>, mut frame: Local<u32>) {
    *frame += 1;
    if *frame == shot.frames {
        commands
            .spawn(Screenshot::image(target.0.clone()))
            .observe(save_to_disk(shot.path.clone()))
            .observe(
                |_: On<ScreenshotCaptured>, mut exit: MessageWriter<AppExit>| {
                    exit.write(AppExit::Success);
                },
            );
    }
}
