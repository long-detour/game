//! On a small road, people greet each other. Whoever meets you looks over and lifts a hand from
//! the wheel, and you lift yours; if you hoot, they wave.
//!
//! The drivers of the other cars are a part of them and hold still, see `drivers.rs`. The one
//! nearest to you is somebody who can move instead.

use crate::{
    drive::{Drive, DriveSet},
    drivers::{DRIVERS, Place, who},
    person::{self, HEAD, Held, Person, Skin, seen::looks},
    shot::Shot,
    sound::Around,
    traffic::Others,
    visit::Visit,
};
use ::traffic::Other;
use bevy::{light::NotShadowCaster, prelude::*};

pub struct GreetPlugin;

impl Plugin for GreetPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Greets>()
            .add_systems(Startup, spawn)
            .add_systems(
                Update,
                (meet, hold)
                    .chain()
                    .after(DriveSet)
                    .before(crate::traffic::place),
            );
    }
}

/// So near they see who's coming, metres.
const SEES: f32 = 62.0;
/// Nearer than this somebody else can become the one who moves.
const TAKES: f32 = 72.0;
/// How long a hand stays up, seconds: to greet, and to wave.
const GREETS: f32 = 1.9;
const WAVES: f32 = 2.4;

/// Somebody in their car, as you meet them.
#[derive(Clone, Copy, Debug)]
struct Met {
    /// The number of their car, and its `life`: somebody else gets another one.
    who: (usize, u32),
    apart: f32,
    /// How fast it gets less, metres a second.
    closing: f32,
    /// They come the other way.
    oncoming: bool,
}

#[derive(Resource, Default)]
pub struct Greets {
    /// Whoever can move now.
    live: Option<(usize, u32)>,
    /// Whom you've greeted: once is enough.
    greeted: Option<(usize, u32)>,
    /// Seconds until the hands go down again.
    theirs: f32,
    yours: f32,
    /// They wave, as you hooted.
    waves: bool,
    /// How far the hands are up, 0 to 1.
    up: [f32; 2],
}

impl Greets {
    /// Whether that one is drawn here, and not as a part of their car.
    pub fn draws(&self, car: usize) -> bool {
        self.live.is_some_and(|(live, _)| live == car)
    }

    /// How far your hand is up, 0 to 1.
    pub fn your_hand(&self) -> f32 {
        self.up[1]
    }

    /// The nearest, unless the one before is nearly as near.
    fn pick(&mut self, all: &[Met]) -> Option<Met> {
        let near = all.iter().filter(|met| met.apart < TAKES);
        let nearest = near.min_by(|a, b| a.apart.total_cmp(&b.apart)).copied();
        let before = all.iter().find(|met| Some(met.who) == self.live).copied();
        let picked = match (before, nearest) {
            (Some(before), Some(nearest)) if before.apart < nearest.apart * 1.5 => Some(before),
            _ => nearest,
        };
        if picked.map(|met| met.who) != self.live {
            self.live = picked.map(|met| met.who);
            (self.theirs, self.up[0], self.waves) = (0.0, 0.0, false);
        }
        picked
    }

    fn live(&mut self, all: &[Met], hoots: bool, dt: f32) {
        let picked = self.pick(all);
        self.theirs = (self.theirs - dt).max(0.0);
        self.yours = (self.yours - dt).max(0.0);
        if let Some(met) = picked {
            let meets = met.oncoming && met.apart < SEES && met.closing > 3.0;
            if meets && self.greeted != Some(met.who) {
                self.greeted = Some(met.who);
                self.theirs = GREETS;
                // You see theirs first.
                self.yours = GREETS + 0.25;
            }
            if hoots && met.apart < SEES {
                (self.theirs, self.waves) = (WAVES, true);
            }
        }
        let wanted = [self.theirs > 0.0, (0.05..GREETS).contains(&self.yours)];
        for (up, wanted) in self.up.iter_mut().zip(wanted) {
            let to = f32::from(u8::from(wanted));
            *up += (to - *up) * (1.0 - (-dt * 8.0).exp());
        }
        if self.theirs == 0.0 && self.up[0] < 0.05 {
            self.waves = false;
        }
    }
}

/// Everybody in `DRIVERS`, to dress the one who moves.
#[derive(Resource)]
struct Figure(Person, Vec<Handle<Mesh>>);

fn spawn(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, skin: Res<Skin>) {
    let bodies: Vec<_> = DRIVERS
        .iter()
        .map(|clothes| meshes.add(person::mesh(clothes)))
        .collect();
    let person = skin.person(&mut commands, bodies[0].clone());
    commands.entity(person.whole).insert(Visibility::Hidden);
    // The car's own shadow hides theirs.
    commands.entity(person.skin).insert(NotShadowCaster);
    commands.insert_resource(Figure(person, bodies));
}

fn meet(
    (drive, others, visit): (Res<Drive>, Res<Others>, Res<Visit>),
    (time, around): (Res<Time>, Res<Around>),
    mut greets: ResMut<Greets>,
    shot: Option<Res<Shot>>,
) {
    let (you, going) = match others.0.afoot {
        Some(at) => (at, Vec3::ZERO),
        None => (drive.car.pos, drive.car.vel),
    };
    let met = |(i, other): (usize, &Other)| {
        let to = other.car.pos - you;
        let ahead = other.car.rot * Vec3::NEG_Z;
        Met {
            who: (i, other.life),
            apart: to.length(),
            closing: (going - other.car.vel).dot(to.normalize_or_zero()),
            // Somebody on foot stands beside the road, and is greeted from both sides.
            oncoming: others.0.afoot.is_some() || ahead.dot(drive.car.rot * Vec3::NEG_Z) < 0.0,
        }
    };
    // Whoever is out of their car can't be in it.
    let out = |other: &Other| {
        let helper = others.0.helper();
        visit.out() && helper.is_some_and(|helper| std::ptr::eq(helper, other))
    };
    let all: Vec<Met> = (others.0.others.iter().enumerate())
        .filter(|(_, other)| !out(other))
        .map(met)
        .collect();
    let dt = time.delta_secs().min(0.05);
    greets.live(&all, around.now.horn > 0.5, dt);
    if shot.is_some_and(|shot| shot.greets) {
        greets.up = [1.0; 2];
    }
}

fn hold(
    mut commands: Commands,
    (greets, figure, drive): (Res<Greets>, Res<Figure>, Res<Drive>),
    (others, time): (Res<Others>, Res<Time>),
    mut dressed: Local<Option<usize>>,
    mut people: Query<(&mut Transform, &mut Visibility, &mut Held)>,
) {
    let Ok((mut at, mut seen, mut held)) = people.get_mut(figure.0.whole) else {
        return;
    };
    let Some((car, _)) = greets.live else {
        seen.set_if_neq(Visibility::Hidden);
        return;
    };
    seen.set_if_neq(Visibility::Visible);
    let other = &others.0.others[car];
    let looks_like = who(other.looks);
    if *dressed != Some(looks_like) {
        *dressed = Some(looks_like);
        let body = figure.1[looks_like].clone();
        commands.entity(figure.0.skin).insert(Mesh3d(body));
    }
    let place = Place::of(other.looks);
    *at = drive.between(&other.before, &other.car) * Transform::from_translation(place.seat);
    let up = greets.up[0];
    let sway = if greets.waves {
        (time.elapsed_secs() * 11.0).sin()
    } else {
        0.0
    };
    let mut pose = place.greets(place.sits(Quat::IDENTITY), up, sway);
    // A glance at you, and back to the road.
    let your_eyes = match others.0.afoot {
        Some(you) => you + Vec3::Y * 1.6,
        None => drive.car.pos + Vec3::Y,
    };
    let eyes = at.transform_point(Vec3::Y * 1.6);
    let (left, high) = looks(at.rotation, eyes, your_eyes);
    let (left, high) = (left.clamp(-1.1, 1.1) * up, high.clamp(-0.3, 0.3) * up);
    pose.turns[HEAD] = Quat::from_rotation_y(left) * Quat::from_rotation_x(high) * pose.turns[HEAD];
    held.0 = pose.unladen();
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn met(who: usize, apart: f32, closing: f32) -> Met {
        Met {
            who: (who, 0),
            apart: apart.abs(),
            closing: closing * apart.signum(),
            oncoming: closing > 10.0,
        }
    }

    #[test]
    fn who_meets_you_greets_once_and_in_time() {
        let mut greets = Greets::default();
        let (mut times, mut before) = (0, 0.0);
        for i in 0..600 {
            // Both do 80 km/h.
            let apart = 200.0 - 44.0 * i as f32 * DT;
            greets.live(&[met(3, apart, 44.0)], false, DT);
            let [theirs, yours] = greets.up;
            times += u32::from(before < 0.5 && theirs >= 0.5);
            before = theirs;
            if (0.0..30.0).contains(&apart) {
                assert!(theirs > 0.9, "{theirs} at {apart} m");
                assert!(apart > 15.0 || yours > 0.8, "you: {yours} at {apart} m");
            }
        }
        assert_eq!(times, 1);
        assert!(greets.up[0] < 0.01 && greets.your_hand() < 0.01);
    }

    #[test]
    fn who_goes_your_way_waves_only_if_you_hoot() {
        let mut greets = Greets::default();
        for _ in 0..120 {
            greets.live(&[met(1, 20.0, 1.0), met(2, 30.0, 0.0)], false, DT);
        }
        assert!(greets.draws(1) && !greets.draws(2));
        assert_eq!(greets.up, [0.0; 2]);
        greets.live(&[met(1, 20.0, 1.0)], true, DT);
        for _ in 0..30 {
            greets.live(&[met(1, 20.0, 1.0)], false, DT);
        }
        assert!(greets.waves && greets.up[0] > 0.9 && greets.your_hand() < 0.1);
    }
}
