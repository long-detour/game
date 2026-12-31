//! Who sits at the table by the window: somebody else each time you come by. Stand beside them or
//! sit down opposite, and they tell you of something there is to find on this road.
//! To add somebody, add them at the end of `GUESTS`: the newest is there first. To have your own
//! piece of the road told of, add a line.

use crate::person::{Clothes, FINGERS, Hat, Pose};
use bevy::prelude::*;
use road::cafe::TABLES;

pub struct Guest {
    pub name: &'static str,
    /// Who thought them up.
    pub by: &'static str,
    pub clothes: Clothes,
    /// What they tell, one after the other.
    pub tells: &'static [&'static str],
}

pub const GUESTS: &[Guest] = &[
    Guest {
        name: "Ilse",
        by: "silver-cocoa-53",
        clothes: Clothes {
            skin: 0xe0b596,
            hair: 0xc2b8a8,
            long: 0.14,
            hat: Hat::None,
            jacket: 0x3f5f7a,
            trousers: 0x3a3a40,
            shoes: 0x2a2320,
            pack: 0x3a3a40,
        },
        tells: &[
            "There's a rowing boat by the lake in mile 1. Take it out, nobody minds.",
            "Down there by the water somebody keeps a fire going. Sit on the log, it's warm.",
            "Row out in mile 4, when it's dark. There's a light on the island.",
        ],
    },
    Guest {
        name: "Teo",
        by: "silver-cocoa-53",
        clothes: Clothes {
            skin: 0x8a5a3c,
            hair: 0x1a1310,
            long: 0.0,
            hat: Hat::Beanie(0xb5532e),
            jacket: 0x4d5538,
            trousers: 0x2c3444,
            shoes: 0x4a3a2c,
            pack: 0x3a3f4a,
        },
        tells: &[
            "I drove into the lake once. The car floats longer than you'd think. Not long enough.",
            "Press T on a mile you know, and race yourself. I lost.",
            "If you wreck it, press V and watch. Then R, and it's as good as new.",
        ],
    },
    Guest {
        name: "Mrs. Lund",
        by: "silver-cocoa-53",
        clothes: Clothes {
            skin: 0xd9aa8c,
            hair: 0x9a9690,
            long: 0.05,
            hat: Hat::Brim(0x5d3a4a),
            jacket: 0x7a4a5e,
            trousers: 0x40353a,
            shoes: 0x2a2320,
            pack: 0x40353a,
        },
        tells: &[
            "People stand at the roadside with their thumb out. Do stop. They're good company.",
            "Hoot when you meet somebody. They wave. It's the only road where they still do.",
            "The crows sit on the road by day. They're quicker than you, don't worry.",
        ],
    },
    Guest {
        name: "Kit",
        by: "silver-cocoa-53",
        clothes: Clothes {
            skin: 0xb07d5a,
            hair: 0x7a2f1c,
            long: 0.08,
            hat: Hat::None,
            jacket: 0xc9a23a,
            trousers: 0x2f4a4a,
            shoes: 0x5b3a22,
            pack: 0x2f4a4a,
        },
        tells: &[
            "This road isn't finished. Anybody can build the next mile. I mean it: anybody.",
            "104.1, after midnight. Trust me. It's E for the radio.",
            "Press P up on the pass, when it lightens. Time stands still, and you can look around.",
        ],
    },
];

/// Where they sit: the ground below them, and facing the table.
pub fn place() -> Transform {
    Transform::from_xyz(TABLES[0].x + 0.82, 0.10, TABLES[0].y + 0.25)
        .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2))
}

/// Their cup, on the table.
pub fn cup() -> Vec3 {
    Vec3::new(TABLES[0].x + 0.30, 0.76, TABLES[0].y + 0.25)
}

/// So near they talk to you, metres, and after so many seconds.
const NEAR: f32 = 1.9;
const AFTER: f32 = 1.0;
/// Seconds until the next thing occurs to them, while you stay.
const THINKS: f32 = 13.0;

#[derive(Default)]
pub struct Table {
    /// Which of `GUESTS` it is.
    pub who: usize,
    /// How much each has told already.
    told: [usize; GUESTS.len()],
    near: f32,
    /// Seconds until they say something again.
    rests: f32,
    clock: f32,
}

impl Table {
    /// Somebody else sits there now. The first is whoever was added last.
    pub fn next(&mut self) {
        self.who = (self.who + GUESTS.len() - 1) % GUESTS.len();
        (self.near, self.rests) = (0.0, 0.0);
    }

    /// `you` is where you stand or sit, in the café's own coordinates.
    pub fn live(&mut self, you: Option<Vec3>, dt: f32) -> Option<String> {
        self.clock += dt;
        self.rests = (self.rests - dt).max(0.0);
        // The wall is between them and whoever stands outside at the window.
        let near = you.is_some_and(|you| you.z < -0.2 && you.distance(place().translation) < NEAR);
        self.near = if near { self.near + dt } else { 0.0 };
        if self.near < AFTER || self.rests > 0.0 {
            return None;
        }
        self.rests = THINKS;
        let guest = &GUESTS[self.who];
        let told = &mut self.told[self.who];
        let words = guest.tells[*told % guest.tells.len()];
        *told += 1;
        Some(if *told == 1 {
            format!(
                "{}: {words}\n({} made {} up)",
                guest.name, guest.by, guest.name
            )
        } else {
            format!("{}: {words}", guest.name)
        })
    }

    /// Both hands round the cup. `look` is how far to the left and up you are, if they see you.
    pub fn pose(&self, look: Option<(f32, f32)>) -> Pose {
        let mut pose = Pose::rest(self.clock);
        let to = place().compute_affine().inverse().transform_point3(cup());
        for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
            let hand = to + Vec3::new(side * 0.055, 0.05, 0.02);
            pose.reach(i, hand, Vec3::new(-side, 0.0, -0.3));
            pose.turns[FINGERS[i]] = Quat::from_rotation_z(-0.7 * side);
        }
        // Out of the window, or at you.
        let (left, up) = look.unwrap_or((-0.7, 0.0));
        pose.look(left, up).unladen()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_tell_one_thing_after_the_other_while_you_stay() {
        let mut table = Table::default();
        let mut said = vec![];
        let mut stay = |table: &mut Table, you: Vec3, seconds: f32| {
            for _ in 0..(seconds * 60.0) as u32 {
                said.extend(table.live(Some(you), 1.0 / 60.0));
            }
        };
        let (beside, window) = (Vec3::new(-2.6, 0.0, -2.3), Vec3::new(-2.9, 0.0, 0.5));
        stay(&mut table, window, 5.0);
        stay(&mut table, beside, 0.5);
        stay(&mut table, Vec3::new(3.0, 0.0, -2.0), 5.0);
        stay(&mut table, beside, 20.0);
        table.next();
        stay(&mut table, beside, 3.0);
        assert_eq!(said.len(), 3, "{said:?}");
        // After the first of the list comes the last, who was added last.
        let last = &GUESTS[GUESTS.len() - 1];
        for (said, told) in said
            .iter()
            .zip([GUESTS[0].tells[0], GUESTS[0].tells[1], last.tells[0]])
        {
            assert!(said.contains(told));
        }
    }

    #[test]
    fn what_they_say_fits_on_the_screen() {
        for guest in GUESTS {
            assert!(!guest.tells.is_empty());
            for told in guest.tells {
                assert!(told.len() <= 100, "{}: {told}", guest.name);
            }
        }
    }
}
