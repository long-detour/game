//! What goes on in the café while you're there: who says what, what's heard, and how they hold
//! themselves.

use super::{Cafe, House, SEEN, guest, house::BAR, keeper};
use crate::{
    drive::Drive,
    person::{Held, seen::looks, talk::Talk},
    shot::Shot,
    sound::Around,
    traffic::Others,
    walk::Walk,
};
use bevy::prelude::*;
use road::cafe::{COUNTER, DEEP, HALF, STOOLS};
use std::f32::consts::PI;

/// The cup before a stool, in the café's own coordinates.
fn before(stool: usize) -> Vec3 {
    Vec3::new(STOOLS[stool].x + 0.12, BAR, COUNTER.0 - 0.12)
}

/// How near its music is to somebody there, in its own coordinates: see `sound::Around::cafe`.
fn heard(p: Vec3) -> f32 {
    /// Metres from the wall to where it's gone.
    const FAR: f32 = 24.0;
    let out = Vec2::new(p.x.abs() - HALF, (p.z + DEEP / 2.0).abs() - DEEP / 2.0);
    let far = out.max(Vec2::ZERO).length();
    // It opens up as you come through the door.
    let inside = (-out.max_element() / 0.8).clamp(0.0, 1.0);
    0.5 * (1.0 - far / FAR).max(0.0) + 0.5 * inside
}

/// Whoever runs it greets you and pours, and the guest has something to tell.
pub fn serve(
    (house, walk, others): (Res<House>, Res<Walk>, Res<Others>),
    (drive, time): (Res<Drive>, Res<Time<Virtual>>),
    (mut cafe, mut talk, mut around): (ResMut<Cafe>, ResMut<Talk>, ResMut<Around>),
    places: Query<&Transform>,
    shot: Option<Res<Shot>>,
) {
    around.now.cafe = 0.0;
    cafe.seat = None;
    let Ok(there) = places.get(house.whole) else {
        return;
    };
    if cafe.seats.is_empty() {
        return;
    }
    let home = there.compute_affine().inverse();
    let you = others.0.afoot.map(|you| home.transform_point3(you));
    cafe.seat = walk
        .sits_at()
        .and_then(|at| cafe.seats.iter().position(|seat| seat.distance(at) < 0.1));
    let stool = cafe.stool();
    let dt = time.delta_secs().min(0.05);
    around.now.cafe = heard(you.unwrap_or(home.transform_point3(drive.car.pos)));
    if let Some((words, ting)) = cafe.keeper.live(you, stool, dt) {
        talk.say(words.into());
        around.now.ting = ting;
    } else if let Some(words) = cafe.table.live(you, dt) {
        talk.say(words);
    }
    // For a picture it has been poured already.
    if shot.is_some() && stool.is_some() && cafe.keeper.cup.is_none() {
        for _ in 0..240 {
            cafe.keeper.live(you, stool, 0.02);
        }
    }
}

/// They look at you when you're near, and the cup comes to where you sit.
pub fn show(
    (house, cafe, others): (Res<House>, Res<Cafe>, Res<Others>),
    (drive, time): (Res<Drive>, Res<Time<Virtual>>),
    mut places: Query<(&mut Transform, &mut Visibility)>,
    mut people: Query<&mut Held>,
) {
    let Ok((&there, _)) = places.get(house.whole) else {
        return;
    };
    if cafe.seats.is_empty() {
        return;
    }
    let high = if cafe.seat.is_some() { 1.3 } else { 1.6 };
    let eyes = others.0.afoot.unwrap_or(drive.car.pos) + Vec3::Y * high;
    let sees = |stands: Transform, head: f32, far: f32| {
        let at = there * stands;
        let near = eyes.distance(at.translation) < far;
        near.then(|| looks(at.rotation, at.translation + Vec3::Y * head, eyes))
    };
    // They face the room: turned round from -Z.
    let turned = Quat::from_rotation_y(PI);
    let stands = Transform::from_translation(keeper::STANDS).with_rotation(turned);
    let cup_at = cafe.stool().or(cafe.keeper.cup).map_or(Vec3::Y, before);
    let cup_from_them = turned.inverse() * (cup_at - keeper::STANDS + Vec3::Y * 0.08);
    let at_table = guest::place();
    let near = eyes.distance(there.translation) < SEEN;
    for (who, at, pose) in [
        (
            &house.keeper,
            stands,
            cafe.keeper.pose(sees(stands, 1.6, 13.0), cup_from_them),
        ),
        (
            &house.guest,
            at_table,
            cafe.table.pose(sees(at_table, 1.1, 4.5)),
        ),
    ] {
        if let Ok(mut held) = people.get_mut(who.whole) {
            let share = 1.0 - (-time.delta_secs().min(0.05) * 7.0).exp();
            held.0 = held.0.towards(&pose, share);
        }
        put(&mut places, who.whole, at, near);
    }
    let cup = Transform::from_translation(cup_at);
    put(&mut places, house.cup, cup, cafe.keeper.cup.is_some());
}

/// Puts something there, and says whether it's seen.
fn put(
    places: &mut Query<(&mut Transform, &mut Visibility)>,
    what: Entity,
    there: Transform,
    seen: bool,
) {
    if let Ok((mut at, mut visible)) = places.get_mut(what) {
        at.set_if_neq(there);
        visible.set_if_neq(if seen {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_music_gets_nearer_all_the_way_in() {
        // From the road to the door, and to the counter.
        let way = [40.0, 24.5, 12.0, 3.0, 0.1, -0.4, -0.8, -3.0];
        let near = way.map(|z| heard(Vec3::new(3.0, 0.0, z)));
        println!("{near:.2?}");
        assert!(near.is_sorted() && near[0] == 0.0 && near[7] == 1.0);
        assert!((0.45..0.51).contains(&near[4]));
    }
}
