//! Drives lap after lap without drawing anything, and says after each what the world holds: `--laps 6`.
//! What grows with every lap is a leak, and makes a long drive slow. The clock
//! goes by frames, so the counts are the same every time, on every computer.

use crate::{dents::Battered, drive::Drive, shot::Shot, world::TheRoad};
use bevy::prelude::*;
use road::MILE;

pub struct LapsPlugin;

impl Plugin for LapsPlugin {
    fn build(&self, app: &mut App) {
        // Again and again, as the camera opens its eyes after the first frame.
        app.add_systems(PostStartup, blind)
            .add_systems(Last, (blind, count));
    }
}

/// With no camera on, nothing is drawn, which would take most of the time.
fn blind(mut cameras: Query<&mut Camera>) {
    for mut camera in &mut cameras {
        camera.is_active = false;
    }
}

const WHAT: [&str; 4] = ["entities", "meshes", "pictures", "materials"];

/// The fewest in each lap: how many there are at one moment depends on what's near.
#[derive(Default)]
struct Laps {
    done: Vec<[usize; 4]>,
    fewest: Option<[usize; 4]>,
    /// When the last one ended, seconds.
    since: f32,
}

impl Laps {
    /// More after every lap, and more than chance does. The first still fills what's kept for good.
    fn leaks(&self) -> Vec<&'static str> {
        let grows = |i: &usize| {
            let n: Vec<_> = self.done.iter().skip(1).map(|lap| lap[*i]).collect();
            let all = n.last().copied().unwrap_or(0) as f32;
            n.len() > 2 && n.is_sorted_by(|a, b| a < b) && all > n[0] as f32 * 1.02
        };
        (0..4).filter(grows).map(|i| WHAT[i]).collect()
    }
}

/// What the other cars near you are made of. How many are near is chance, and a lap with more of them
/// than the one before isn't a leak; their own number is fixed.
fn parts_of_others(world: &mut World) -> usize {
    let mut cars = world.query::<(Entity, &Battered)>();
    let others: Vec<_> = cars
        .iter(world)
        .filter(|(_, car)| car.who.is_some())
        .map(|(car, _)| car)
        .collect();
    let mut children = world.query::<&Children>();
    let children = children.query(world);
    others
        .into_iter()
        .map(|car| children.iter_descendants(car).count())
        .sum()
}

fn count(world: &mut World, mut laps: Local<Laps>) {
    let shot = world.resource::<Shot>();
    let (from, wanted) = (shot.at, shot.laps as usize);
    let s = world.resource::<Drive>().s;
    let lap = world.resource::<TheRoad>().0.len() as f32 * MILE;
    let time = world.resource::<Time>().elapsed_secs();
    let now = [
        world.query::<Entity>().iter(world).count() - parts_of_others(world),
        world.resource::<Assets<Mesh>>().len(),
        world.resource::<Assets<Image>>().len(),
        world.resource::<Assets<StandardMaterial>>().len(),
    ];
    let fewest = laps.fewest.get_or_insert(now);
    for (fewest, now) in fewest.iter_mut().zip(now) {
        *fewest = now.min(*fewest);
    }
    if s < from + (laps.done.len() + 1) as f32 * lap {
        // It drives a lap in half of that.
        if time - laps.since > lap / 8.0 {
            println!("Lap {}: the car is stuck at {s:.0} m", laps.done.len() + 1);
            world.write_message(AppExit::Success);
        }
        return;
    }
    laps.since = time;
    let fewest = laps.fewest.take().unwrap_or(now);
    laps.done.push(fewest);
    let said: Vec<_> = (0..4)
        .map(|i| format!("{} {}", fewest[i], WHAT[i]))
        .collect();
    let n = laps.done.len();
    println!(
        "Lap {n}, {time:.0} s: at least {}{}",
        said.join(", "),
        memory()
    );
    if n < wanted {
        return;
    }
    // tools/check.sh reads this.
    match laps.leaks()[..] {
        [] => println!("Nothing grows with every lap."),
        ref leaks => println!("More with every lap: {}", leaks.join(", ")),
    }
    world.write_message(AppExit::Success);
}

/// Where the system says it: Linux.
fn memory() -> String {
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let line = status.lines().find_map(|line| line.strip_prefix("VmRSS:"));
    let kb = line.and_then(|line| line.split_whitespace().next()?.parse::<f32>().ok());
    kb.map_or_else(String::new, |kb| format!(", {:.0} MB", kb / 1024.0))
}
