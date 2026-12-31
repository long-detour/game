//! Sitting down, on a log by the fire or at the counter of a café: stand still beside a free one and you do; walk and you're up.

use super::{Walk, boat::Boat};
use crate::{cafe::Cafe, camp::Camp, hitch::Near};
use bevy::prelude::*;

/// So near to a log, metres, and for so many seconds.
const NEAR: f32 = 0.8;
const STILL: f32 = 0.5;
/// Your eyes over the ground, sitting on one, metres.
const EYES: f32 = 1.02;

/// Where you sit, and how far down you are.
#[derive(Default)]
pub struct Rest {
    seat: Vec3,
    still: f32,
    /// 0 stands, 1 sits.
    pub low: f32,
}

impl Rest {
    fn live(&mut self, seat: Option<Vec3>, moves: bool, dt: f32) {
        self.still = if moves || seat.is_none() {
            0.0
        } else {
            self.still + dt
        };
        if let Some(seat) = seat {
            self.seat = seat;
        }
        let wanted = f32::from(u8::from(self.still > STILL));
        self.low += (wanted - self.low) * (1.0 - (-3.5 * dt).exp());
        if self.low < 0.001 {
            self.low = 0.0;
        }
    }

    /// Where you sit, if you do.
    pub fn at(&self) -> Option<Vec3> {
        (self.low > 0.5).then_some(self.seat)
    }

    /// Your eyes, if they'd be at `standing` otherwise.
    pub fn eyes(&self, standing: Vec3) -> Vec3 {
        standing.lerp(self.seat + Vec3::Y * EYES, self.low)
    }
}

pub fn rest(
    mut walk: ResMut<Walk>,
    (camp, cafe): (Res<Camp>, Res<Cafe>),
    (near, boat): (Res<Near>, Res<Boat>),
    time: Res<Time<Virtual>>,
) {
    let at = walk.legs.at;
    let taken = |seat: &Vec3| {
        let who = near.hiker.as_ref();
        who.is_some_and(|who| who.feet.at.distance(*seat) < 1.0)
    };
    let mut seats = camp.seats.iter().chain(&cafe.seats).copied();
    let seat =
        seats.find(|seat| walk.out && !boat.aboard && at.distance(*seat) < NEAR && !taken(seat));
    let moves = walk.legs.going.with_y(0.0).length() > 0.1;
    walk.rest.live(seat, moves, time.delta_secs().min(0.05));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standing_still_sits_down_and_walking_gets_up() {
        let mut rest = Rest::default();
        let (seat, up) = (Vec3::new(3.0, 2.0, 1.0), Vec3::new(3.4, 3.68, 1.0));
        let mut run = |seat, moves, seconds: f32| {
            let (mut fastest, mut before) = (0.0f32, rest.eyes(up));
            for _ in 0..(seconds * 60.0) as u32 {
                rest.live(seat, moves, 1.0 / 60.0);
                let now = rest.eyes(up);
                fastest = fastest.max(now.distance(before) * 60.0);
                before = now;
            }
            assert!(fastest < 3.0, "{fastest} m/s is a fall");
            before
        };
        // Past it, on foot; then a stop beside it; then on.
        assert_eq!(run(Some(seat), true, 1.0), up);
        assert!(run(Some(seat), false, 3.0).distance(seat + Vec3::Y * EYES) < 0.01);
        assert!(run(None, true, 3.0).distance(up) < 0.01);
    }
}
