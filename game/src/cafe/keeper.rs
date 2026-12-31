//! Whoever runs the place: looks up when you come in, pours you a coffee when you sit down, and
//! says goodbye.

use crate::person::{self, Clothes, HEAD, Hat, Pose};
use bevy::prelude::*;
use road::cafe::{COUNTER, DEEP, HALF};

pub const CLOTHES: Clothes = Clothes {
    skin: 0xd8a988,
    hair: 0x8d8a86,
    long: 0.04,
    hat: Hat::None,
    jacket: 0x9c3b2e,
    trousers: 0x2f3b45,
    shoes: 0x2a211c,
    pack: 0x2f3b45,
};

/// Where they stand, behind the counter.
pub const STANDS: Vec3 = Vec3::new(-1.6, 0.03, COUNTER.0 - 0.78);

const HELLO: [&str; 3] = [
    "Come in, come in! You drove through all that?",
    "Back again! Sit down, it's still raining up there.",
    "There you are. I could hear your engine down from the pass.",
];
const POURS: [&str; 3] = [
    "There. Black, and hot. Take your time, the road won't go anywhere.",
    "One coffee. On the house, for whoever came over the pass at night.",
    "Here you go. People ask me how far it is. I say: you're halfway.",
];
const LEAVES: [&str; 3] = [
    "Drive carefully! And come by again, everybody does.",
    "Safe travels. Say hello to the lake for me.",
    "Mind the first bend, it's still wet. Bye!",
];

/// The bell over the door, and the cup on its saucer.
const BELL: f32 = 1.0;
const CUP: f32 = 2.0;

/// Seconds on the stool until there's a cup, and how long it takes to pour it.
const WAITS: f32 = 1.2;
const POURING: f32 = 2.2;

#[derive(Default)]
pub struct Keeper {
    /// You're inside.
    inside: bool,
    /// How often you've come in.
    visits: usize,
    /// Seconds you've been on that stool.
    sat: f32,
    /// The stool with a cup before it.
    pub cup: Option<usize>,
    /// 0 to 1: how far the hand has gone to that stool.
    reach: f32,
    clock: f32,
}

/// Whether somebody at `p`, in the café's own coordinates, is in it.
fn within(p: Vec3) -> bool {
    p.x.abs() < HALF && p.z < -0.2 && p.z > -DEEP && p.y.abs() < 2.0
}

impl Keeper {
    /// `you` is where you stand and `stool` the one you sit on. Answers with what they say, and what rings:
    /// `sound::Around::ting`.
    pub fn live(
        &mut self,
        you: Option<Vec3>,
        stool: Option<usize>,
        dt: f32,
    ) -> Option<(&'static str, f32)> {
        self.clock += dt;
        let inside = you.is_some_and(within);
        let came = inside && !self.inside;
        // Out of the door, not only on the doorstep.
        let left = self.inside && you.is_none_or(|you| you.z > 0.6);
        self.sat = if stool.is_some() { self.sat + dt } else { 0.0 };
        let pours = stool.is_some() && self.cup != stool && self.sat > WAITS;
        let wanted = f32::from(u8::from(pours));
        self.reach += (wanted - self.reach) * (1.0 - (-dt * 4.0).exp());
        let which = self.visits.saturating_sub(1) % HELLO.len();
        if came {
            self.inside = true;
            self.visits += 1;
            return Some((HELLO[(self.visits - 1) % HELLO.len()], BELL));
        }
        if left {
            (self.inside, self.cup) = (false, None);
            return Some((LEAVES[which], BELL));
        }
        if pours && self.sat > WAITS + POURING {
            self.cup = stool;
            return Some((POURS[which], CUP));
        }
        None
    }

    /// How they hold themselves. `look` is how far to the left and up you are, `to` where the cup
    /// goes, from where they stand.
    pub fn pose(&self, look: Option<(f32, f32)>, to: Vec3) -> Pose {
        let mut pose = Pose::default();
        // Wipes the counter, whatever happens.
        let round = Vec2::from_angle(self.clock * 2.6) * Vec2::new(0.13, 0.05);
        let wipes = Vec3::new(0.24 + round.x, super::BAR + 0.03, -0.50 + round.y);
        let hand = wipes.lerp(to, self.reach);
        pose.turns[person::HIPS] = Quat::from_rotation_x(-0.10 - 0.12 * self.reach);
        pose.reach(1, hand, Vec3::NEG_Y);
        pose.turns[person::FINGERS[1]] = Quat::from_rotation_z(-0.35);
        let (left, up) = look.unwrap_or((-0.1, -0.35));
        pose = pose.look(left, up);
        pose.turns[HEAD] = Quat::from_rotation_x(0.06) * pose.turns[HEAD];
        pose.unladen()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_visit() {
        let mut keeper = Keeper::default();
        let mut said = vec![];
        let mut stay = |you: Option<Vec3>, stool, seconds: f32| {
            for _ in 0..(seconds * 60.0) as u32 {
                said.extend(keeper.live(you, stool, 1.0 / 60.0).map(|(words, _)| words));
            }
        };
        let (door, bar) = (Vec3::new(3.0, 0.0, 1.5), Vec3::new(-1.1, 0.0, -3.0));
        stay(None, None, 3.0);
        stay(Some(door), None, 2.0);
        stay(Some(bar), None, 2.0);
        stay(Some(bar), Some(2), 10.0);
        // To the door and back in again isn't a goodbye.
        stay(Some(Vec3::new(3.0, 0.0, -0.1)), None, 1.0);
        stay(Some(door), None, 5.0);
        stay(Some(bar), None, 1.0);
        assert_eq!(said, [HELLO[0], POURS[0], LEAVES[0], HELLO[1]]);
        assert_eq!(keeper.cup, None);
    }
}
