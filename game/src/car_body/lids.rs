//! The coupe's bonnet and boot lid, cut out of its deck.

use super::{
    panels::Panel,
    shape::hex,
    skin::{deck_at, shoulder},
};
use bevy::prelude::*;
use coach::{Fold, Hinge, Outline, cut};
use std::f32::consts::TAU;

/// A lid, seen from above.
#[derive(Clone, Copy)]
pub struct Lid {
    /// How far it reaches from the middle of the car, and from where to where along it.
    pub half: f32,
    pub z: [f32; 2],
}

pub const BONNET: Lid = Lid {
    half: 0.60,
    z: [-1.86, -0.66],
};
pub const BOOT: Lid = Lid {
    half: 0.60,
    z: [1.46, 1.98],
};

const FOLD: Fold = Fold {
    radius: 0.003,
    deep: 0.028,
    steps: 3,
};
/// How far under its skin a lid has its frame, metres.
const FRAME: f32 = 0.024;

impl Lid {
    fn outline(&self) -> Outline {
        let [front, rear] = self.z;
        let corners = [
            Vec2::new(-self.half, front),
            Vec2::new(self.half, front),
            Vec2::new(self.half, rear),
            Vec2::new(-self.half, rear),
        ];
        Outline::new(&corners, 0.05)
    }
}

/// What cuts both lids out of the body.
pub struct Openings([Outline; 2]);

impl Openings {
    pub fn new() -> Self {
        Self([BONNET, BOOT].map(|lid| lid.outline()))
    }

    /// Metres from the edge of the nearer lid, less than 0 on it.
    pub fn distance(&self, p: Vec3) -> f32 {
        if p.y < shoulder(p.z) {
            return f32::INFINITY;
        }
        let at = Vec2::new(p.x, p.z);
        self.0[0].distance(at).min(self.0[1].distance(at))
    }
}

/// `under` is the colour of its lower side; without one it has none, as nobody opens it. That's most of the
/// work.
fn lid(lid: Lid, under: Option<LinearRgba>) -> Panel {
    const SIZE: [usize; 2] = [29, 31];
    let outline = lid.outline();
    let [front, rear] = lid.z;
    let at = |r: f32, c: f32| {
        let z = front - 0.02 + (rear - front + 0.04) * r / (SIZE[0] - 1) as f32;
        let x = (lid.half + 0.02) * (c / (SIZE[1] - 1) as f32 * 2.0 - 1.0);
        deck_at(z, x)
    };
    let off = |p: Vec3| outline.distance(Vec2::new(p.x, p.z));
    let inside = Vec3::new(0.0, 0.3, (front + rear) / 2.0);
    let mut panel = Panel::default();
    panel.paint.sheet(&cut(SIZE, inside, Some(FOLD), at, off));
    let Some(under) = under else {
        return panel;
    };
    // Darker between the ribs.
    panel.under.colour = LinearRgba::rgb(under.red * 0.3, under.green * 0.3, under.blue * 0.3);
    let skin = cut(SIZE, inside, None, at, |p| off(p) - FOLD.radius);
    panel.under.sheet(&skin.inner(0.004));
    // The frame that keeps it stiff: a second sheet with holes in it.
    let holes = holes(lid);
    let frame = cut(
        [57, 61],
        inside,
        None,
        |r, c| at(r / 2.0, c / 2.0),
        |p| {
            let nearest = holes
                .iter()
                .map(|hole| hole.distance(Vec2::new(p.x, p.z)))
                .fold(f32::INFINITY, f32::min);
            off(p).max(-nearest)
        },
    );
    panel.under.colour = under;
    panel.under.sheet(&frame.inner(FRAME));
    panel
}

/// Between the ribs of its frame.
fn holes(lid: Lid) -> Vec<Outline> {
    const RIB: f32 = 0.035;
    const EDGE: f32 = 0.07;
    let long = lid.z[1] - lid.z[0];
    let rows = if long > 0.9 { 3 } else { 2 };
    let high = (long - 2.0 * EDGE) / rows as f32;
    let wide = (lid.half - EDGE) * 2.0 / 3.0;
    let mut holes = vec![];
    for row in 0..rows {
        for col in 0..3 {
            let low = Vec2::new(
                -lid.half + EDGE + wide * col as f32,
                lid.z[0] + EDGE + high * row as f32,
            ) + RIB / 2.0;
            let top = low + Vec2::new(wide, high) - RIB;
            let corners = [low, Vec2::new(top.x, low.y), top, Vec2::new(low.x, top.y)];
            holes.push(Outline::new(&corners, 0.04));
        }
    }
    holes
}

pub fn bonnet(under: Option<LinearRgba>) -> Panel {
    let mut panel = lid(BONNET, under);
    // The hook that its latch catches.
    let at = deck_at(BONNET.z[0] + 0.05, 0.0) - Vec3::Y * (FRAME + 0.004);
    let hook: Vec<Vec3> = (0..=8)
        .map(|i| (TAU / 2.0 * i as f32 / 8.0).sin_cos())
        .map(|(sin, cos)| at + Vec3::new(0.022 * cos, -0.04 * sin, 0.0))
        .collect();
    panel.under.colour = hex(0x9a9a9c);
    panel.under.tube(&hook, 0.004, 6);
    panel
}

pub fn boot(under: Option<LinearRgba>) -> Panel {
    let mut panel = lid(BOOT, under);
    // A handle to lift it by.
    let handle: Vec<Vec3> = (0..=8)
        .map(|i| i as f32 / 4.0 - 1.0)
        .map(|k| {
            let up = 0.014 * (1.0 - k * k).max(0.0).sqrt();
            deck_at(BOOT.z[1] - 0.045, 0.085 * k) + Vec3::Y * up
        })
        .collect();
    panel.chrome.tube(&handle, 0.007, 8);
    panel
}

/// It opens from the front, as on most cars.
pub fn bonnet_hinge() -> Hinge {
    let [front, rear] = BONNET.z;
    let middle = deck_at((front + rear) / 2.0, 0.0);
    Hinge {
        at: deck_at(rear - 0.02, 0.0) - Vec3::Y * 0.03,
        axis: Vec3::X,
        opens: 1.05,
        carries: Vec3::NEG_Z * 0.02,
        latch: Vec3::new(0.0, 0.76, front),
        beside: [Vec3::new(-0.7, 0.6, front), Vec3::new(0.7, 0.6, front)],
        springs: 0.16,
        tears: 0.62,
        middle: middle - Vec3::Y * 0.02,
    }
}

pub fn boot_hinge() -> Hinge {
    let [front, rear] = BOOT.z;
    let middle = deck_at((front + rear) / 2.0, 0.0);
    Hinge {
        at: deck_at(front + 0.02, 0.0) - Vec3::Y * 0.03,
        axis: Vec3::NEG_X,
        opens: 1.25,
        carries: Vec3::Z * 0.02,
        latch: Vec3::new(0.0, 0.80, rear),
        beside: [Vec3::new(-0.7, 0.6, rear), Vec3::new(0.7, 0.6, rear)],
        springs: 0.14,
        tears: 0.55,
        middle: middle - Vec3::Y * 0.02,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_open_upwards() {
        for (hinge, lid) in [(bonnet_hinge(), BONNET), (boot_hinge(), BOOT)] {
            let long = lid.z[1] - lid.z[0];
            let up = hinge.turned(hinge.opens, hinge.latch).y - hinge.latch.y;
            assert!(up > long * 0.75, "{up} m up, {long} m long");
        }
    }

    #[test]
    fn a_lid_has_holes_in_its_frame_only() {
        let panel = bonnet(Some(LinearRgba::WHITE));
        assert!(panel.paint.positions.len() > 700);
        assert!(panel.under.positions.len() > panel.paint.positions.len());
    }
}
