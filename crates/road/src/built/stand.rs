//! What stands beside the road, and where.

use super::Built;
use crate::{
    HALF_WIDTH, MILE,
    mile::{Along, Kind, Prop, Row, Side},
    noise::{hash, smoothstep},
};
use glam::{Vec2, Vec3};
use std::f32::consts::FRAC_PI_2;

impl Built {
    pub(super) fn stand(&self, kind: Kind, s: f32, lateral: f32, turn: f32) -> Prop {
        let frame = self.at(s);
        let flat = Vec3::new(frame.right.x, 0.0, frame.right.z).normalize();
        let p = frame.pos + flat * lateral;
        let heading = frame.fwd.x.atan2(-frame.fwd.z);
        Prop {
            kind,
            pos: Vec3::new(p.x, self.height(p.x, p.z), p.z),
            yaw: turn - heading,
            scale: 1.0,
            variety: hash(s as i32, lateral as i32, 5),
        }
    }

    /// The poles, fences and walls.
    pub fn rows(&self) -> Vec<Row> {
        let row = |&(along, from, to, lateral): &(Along, f32, f32, f32)| {
            let many = ((to - from) / along.step()) as i32;
            let point = |i| {
                let s = from + i as f32 * along.step();
                self.stand(Kind::Post, s, lateral, 0.0).pos
            };
            let points = (0..=many).map(point).collect();
            Row {
                along,
                from,
                points,
            }
        };
        self.mile.rows.iter().map(row).collect()
    }

    pub(super) fn stand_things(&self) -> Vec<Prop> {
        let mut props = vec![];
        props.push(self.stand(Kind::MileSign, 24.0, HALF_WIDTH + 3.0, 0.0));
        for &(kind, s, lateral) in &self.mile.placed {
            // A house looks at the road.
            let turn = if kind == Kind::Cafe {
                -FRAC_PI_2 * lateral.signum()
            } else {
                0.0
            };
            let mut prop = self.stand(kind, s, lateral, turn);
            // A tree somebody chose a place for is a fine one.
            if matches!(kind, Kind::Pine | Kind::Broadleaf) {
                prop.scale = 1.3;
            }
            props.push(prop);
        }
        let railed = |s: f32, side: Side| {
            let rails = &self.mile.rails;
            rails
                .iter()
                .any(|r| r.2 == side && s > r.0 - 3.0 && s < r.1 + 3.0)
        };
        for i in 1..(MILE / 40.0) as i32 {
            let s = i as f32 * 40.0;
            for side in [Side::Left, Side::Right] {
                let lateral = side.sign() * (self.bench(s, side.sign()) + 0.5);
                let post = self.stand(Kind::Post, s, lateral, 0.0);
                if !railed(s, side) && !self.on_drive(post.pos.x, post.pos.z, 0.5) {
                    props.push(post);
                }
            }
        }
        self.point_out_bends(&mut props);
        self.plant(&mut props);
        props
    }

    /// Tight bends get arrows on the outside, turned towards who's coming.
    fn point_out_bends(&self, props: &mut Vec<Prop>) {
        let mut s = 30.0;
        while s < MILE - 30.0 {
            let k = self.at(s).curvature;
            if k.abs() < 1.0 / 95.0 {
                s += 1.0;
                continue;
            }
            let (kind, side) = if k > 0.0 {
                (Kind::ChevronRight, Side::Left)
            } else {
                (Kind::ChevronLeft, Side::Right)
            };
            let lateral = side.sign() * (self.bench(s, side.sign()) + 1.5);
            props.push(self.stand(kind, s, lateral, side.sign() * 0.25));
            s += 15.0;
        }
    }

    /// Trees, bushes and rocks on a jittered grid, as thick as the mile's `trees` says.
    fn plant(&self, props: &mut Vec<Prop>) {
        const GRID: f32 = 6.5;
        let mut kept: Vec<Vec2> = props.iter().map(|p| Vec2::new(p.pos.x, p.pos.z)).collect();
        let mut barns: Vec<Vec2> = vec![];
        // Nothing grows into the wires, a fence or a wall.
        for row in self.rows() {
            if let [alone] = row.points[..] {
                kept.push(Vec2::new(alone.x, alone.z));
                if row.along == Along::Barn {
                    barns.push(Vec2::new(alone.x, alone.z));
                }
            }
            for ends in row.points.windows(2) {
                let pieces = (ends[0].distance(ends[1]) / 3.0).ceil();
                kept.extend((0..pieces as i32).map(|i| {
                    let p = ends[0].lerp(ends[1], i as f32 / pieces);
                    Vec2::new(p.x, p.z)
                }));
            }
        }
        for row in 0..(-self.end.z / GRID) as i32 {
            for column in -62..=62 {
                let (h1, h2) = (hash(column, row, 1), hash(column, row, 2));
                let z = -(row as f32 + h1) * GRID;
                let middle = self.describe(0.0, z);
                let x = -middle.across + (column as f32 + h2) * GRID;
                let land = self.describe(x, z);
                let density = (self.mile.trees)(land);
                let dice = hash(column, row, 3);
                if dice > density && dice > 0.06 {
                    continue;
                }
                let (height, s, lateral) = self.section(x, z);
                let clear = lateral.abs() - self.bench(s, lateral.signum());
                let wet = self.mile.water.is_some_and(|w| height < w + 0.5);
                // On the outside of a bend, more room for whoever comes off it.
                let bend = -self.at(s).curvature * lateral.signum();
                let verge = 3.2 + 6.0 * smoothstep(1.0 / 600.0, 1.0 / 200.0, bend);
                if clear < verge || wet || self.on_drive(x, z, 2.0) {
                    continue;
                }
                let place = Vec2::new(x, z);
                // One sees a barn from the road, and it has a yard.
                if barns.iter().any(|b| b.distance(place) < 15.0) {
                    continue;
                }
                if clear < 12.0 && kept.iter().any(|k| k.distance(place) < 3.5) {
                    continue;
                }
                let pick = hash(column, row, 4);
                let size = hash(column, row, 5);
                let open = dice > density;
                let kind = what_grows(open, clear < verge + 2.2, pick);
                props.push(Prop {
                    kind,
                    pos: Vec3::new(x, height, z),
                    yaw: pick * 61.0,
                    scale: aged(kind, size),
                    variety: hash(column, row, 6),
                });
            }
        }
    }
}

/// How tall a tree is, 1 for most: three in ten are young, and one in eight is old and stands above
/// the others, so the woods have no even top.
/// Bushes and rocks are of any size. `dice` is 0 to 1.
pub(crate) fn aged(kind: Kind, dice: f32) -> f32 {
    if !matches!(kind, Kind::Pine | Kind::Broadleaf) {
        0.7 + 0.65 * dice
    } else if dice < 0.3 {
        0.5 + 0.9 * dice
    } else if dice < 0.875 {
        0.77 + 0.7 * (dice - 0.3)
    } else {
        // A birch that towers over firs looks like a palm.
        let most = if kind == Kind::Pine { 0.5 } else { 0.1 };
        1.2 + most * (dice - 0.875) / 0.125
    }
}

/// On `open` ground, at the `edge` of the woods or in them; `pick` is a dice, 0 to 1.
fn what_grows(open: bool, edge: bool, pick: f32) -> Kind {
    if open {
        // Open ground: something low, now and then.
        if pick < 0.75 { Kind::Bush } else { Kind::Rock }
    } else if edge {
        Kind::Bush
    } else if pick < 0.72 {
        Kind::Pine
    } else if pick < 0.90 {
        Kind::Broadleaf
    } else {
        Kind::Bush
    }
}
