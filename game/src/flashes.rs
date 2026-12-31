//! Looks at every frame of a drive for flashes that could give somebody a seizure:
//! `--screenshot NAME --flashes yes`, with the other options that pictures have. `tools/flashes.sh` drives everywhere.

use crate::shot::{Shot, Target};
use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, ScreenshotCaptured},
};
use flashes::{TOO_MANY, Watch, squares};

pub struct FlashesPlugin;

impl Plugin for FlashesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Seen>()
            .add_systems(Update, (look, judge).chain());
    }
}

/// While the game starts, its first frames can be anything.
const FIRST: u32 = 10;

/// How light each picture's squares are. They come back from the graphics card in any order.
#[derive(Resource, Default)]
struct Seen(Vec<(u32, Vec<f32>)>);

fn look(mut commands: Commands, shot: Res<Shot>, target: Res<Target>, mut frame: Local<u32>) {
    *frame += 1;
    let now = *frame;
    if now <= FIRST || now > FIRST + shot.frames {
        return;
    }
    commands.spawn(Screenshot::image(target.0.clone())).observe(
        move |taken: On<ScreenshotCaptured>, mut seen: ResMut<Seen>| {
            let pixels = taken.image.data.as_deref().unwrap_or_default();
            let lights = squares(taken.image.width() as usize, pixels);
            seen.0.push((now - FIRST, lights));
        },
    );
}

fn judge(shot: Res<Shot>, mut seen: ResMut<Seen>, mut exit: MessageWriter<AppExit>) {
    if seen.0.len() < shot.frames as usize {
        return;
    }
    seen.0.sort_by_key(|(frame, _)| *frame);
    let mut watch = Watch::default();
    for (frame, lights) in &seen.0 {
        watch.see(*frame as f32 * 0.033, lights);
    }
    let worst = watch.worst();
    let name = &shot.path;
    println!(
        "{name}: at most {} in a second, over {:.0}% of the picture, {:.1} s after {:.0} m",
        worst.flashes,
        worst.share * 100.0,
        worst.at,
        shot.at
    );
    exit.write(if worst.flashes < TOO_MANY {
        AppExit::Success
    } else {
        AppExit::error()
    });
}
