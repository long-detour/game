//! What a crash does to the way the car drives.

use crate::{Car, hub};
use glam::Vec3;
use wreck::Wreck;

/// All zero for a car that nothing has happened to.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bent {
    /// How far each wheel points from where it should, radians to the right.
    pub toe: [f32; 4],
    /// How far the top of each leans to the left, radians. Only seen: tyres don't feel it.
    pub lean: [f32; 4],
    /// How far each has been pushed from its place, metres in the car's frame.
    pub shift: [Vec3; 4],
    /// Newton metres with which metal rubs on each.
    pub rub: [f32; 4],
    /// The part of the engine's pull that's lost.
    pub weak: f32,
}

/// Even a wreck can be driven to the next bend: nobody has to press R.
const MOST_TOE: f32 = 0.07;
const MOST_LEAN: f32 = 0.30;
const MOST_SHIFT: f32 = 0.16;
pub const MOST_RUB: f32 = 260.0;
/// Room between a tyre and the wing round it, in metres.
const ARCH: f32 = 0.05;
const MOST_WEAK: f32 = 0.45;

impl Bent {
    fn new(wreck: &Wreck) -> Self {
        let mut bent = Self::default();
        for i in 0..4 {
            let at = hub(i) + Vec3::Y * 0.4;
            let (before, behind) = (
                wreck.moved_at(at - Vec3::Z * 0.3),
                wreck.moved_at(at + Vec3::Z * 0.3),
            );
            let inner = wreck.moved_at(at - Vec3::X * at.x.signum() * 0.4);
            let here = wreck.moved_at(at);
            // The mount turns with the metal round it: along its length, and across the car.
            let turn = (before.x - behind.x) / 0.6 + (here.z - inner.z) * at.x.signum() / 0.8;
            bent.toe[i] = (turn * 0.35).clamp(-MOST_TOE, MOST_TOE);
            let [low, high] = [-0.25, 0.25].map(|up| wreck.moved_at(at + Vec3::Y * up));
            bent.lean[i] = ((low.x - high.x) / 0.5).clamp(-MOST_LEAN, MOST_LEAN);
            let shift = (here * 0.4).with_y(0.0);
            bent.shift[i] = shift.clamp_length_max(MOST_SHIFT);
            // The wing beyond the wheel is pushed onto the tyre, from the end or from the side.
            let wing = wreck.moved_at(at + Vec3::Z * at.z.signum() * 0.35);
            let onto = (-wing.z * at.z.signum()).max(-wing.x * at.x.signum());
            bent.rub[i] = ((onto - ARCH) * 900.0).clamp(0.0, MOST_RUB);
        }
        let engine = wreck.moved_at(Vec3::new(0.0, 0.5, -1.4)).length();
        bent.weak = ((engine - 0.15) * 0.8).clamp(0.0, MOST_WEAK);
        bent
    }
}

impl Car {
    /// Looks at what the metal has become.
    pub(crate) fn feel(&mut self, wreck: &Wreck) {
        self.bent = Bent::new(wreck);
    }
}
