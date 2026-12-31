//! How metal gives way.

use bevy::{mesh::VertexAttributeValues, prelude::*};
use car::Knock;

/// No part moves farther than this from where it was, metres.
const DEEPEST: f32 = 0.28;

#[derive(Clone, Copy)]
pub struct Dent {
    at: Vec3,
    push: Vec3,
    depth: f32,
    radius: f32,
}

impl Dent {
    pub fn new(knock: &Knock) -> Self {
        let depth = ((knock.speed - 1.0) * 0.021).clamp(0.02, 0.25);
        Self {
            at: knock.at,
            push: knock.push,
            depth,
            radius: 0.32 + depth * 1.8,
        }
    }

    /// 1 in the middle, 0 at the edge and outside.
    fn share(&self, p: Vec3) -> f32 {
        let from = p - self.at;
        let deep = from.dot(self.push);
        let across = from - self.push * deep;
        let k = (across.length_squared() + 0.4 * deep * deep) / (self.radius * self.radius);
        (1.0 - k).max(0.0).powi(2)
    }

    /// How far it moves a point. Metal creases, so it isn't a smooth bowl.
    fn moves(&self, p: Vec3) -> Vec3 {
        let share = self.share(p);
        if share == 0.0 {
            return Vec3::ZERO;
        }
        let wave = |a: f32, b: f32, c: f32| (p.x * a + p.y * b + p.z * c).sin();
        let crease = 0.22 * wave(19.0, 11.0, 14.0) + 0.16 * wave(-23.0, 31.0, 17.0);
        let aside = Vec3::new(
            wave(9.0, 21.0, 16.0),
            wave(17.0, -8.0, 22.0),
            wave(-14.0, 19.0, 11.0),
        );
        (self.push * (1.0 + crease) + aside * 0.14) * self.depth * share
    }
}

pub fn bend_mesh(mesh: &mut Mesh, whole: &Mesh, dents: &[Dent], offset: Vec3) {
    let floats = |mesh: &Mesh, which| match mesh.attribute(which) {
        Some(VertexAttributeValues::Float32x3(v)) => v.clone(),
        _ => vec![],
    };
    let first = floats(whole, Mesh::ATTRIBUTE_POSITION);
    let mut at = floats(mesh, Mesh::ATTRIBUTE_POSITION);
    let mut normals = floats(mesh, Mesh::ATTRIBUTE_NORMAL);
    let mut colours = match mesh.attribute(Mesh::ATTRIBUTE_COLOR) {
        Some(VertexAttributeValues::Float32x4(v)) => v.clone(),
        _ => vec![],
    };
    for dent in dents {
        for (((p, n), c), first) in at
            .iter_mut()
            .zip(&mut normals)
            .zip(&mut colours)
            .zip(&first)
        {
            let here = Vec3::from(*p) + offset;
            let share = dent.share(here);
            if share == 0.0 {
                continue;
            }
            // Where it ends up, from where it once was: what's pressed flat gives no more.
            let first = Vec3::from(*first) + offset;
            let before = here - first;
            let ends = |p: Vec3| (before + dent.moves(p)).clamp_length_max(DEEPEST);
            let moved = ends(here);
            // How the sheet turns there, from how its neighbours move.
            const STEP: f32 = 0.008;
            let slope = |axis: Vec3| axis + (ends(here + axis * STEP) - moved) / STEP;
            let (x, y, z) = (slope(Vec3::X), slope(Vec3::Y), slope(Vec3::Z));
            let turn = Mat3::from_cols(y.cross(z), z.cross(x), x.cross(y));
            let normal = (turn * Vec3::from(*n)).normalize_or(Vec3::from(*n));
            *n = normal.to_array();
            *p = (first + moved - offset).to_array();
            // Scraped and dirty.
            let dull = 1.0 - 0.45 * share * (dent.depth / 0.10).min(1.0);
            for c in &mut c[..3] {
                *c *= dull;
            }
        }
    }
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, at);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::{asset::RenderAssetUsages, mesh::PrimitiveTopology};

    fn sheet() -> Mesh {
        let (mut at, mut normals) = (vec![], vec![]);
        for i in 0..40 {
            for k in 0..20 {
                at.push([-0.8 + 0.04 * i as f32, 0.2 + 0.03 * k as f32, -2.0]);
                normals.push([0.0, 0.0, -1.0]);
            }
        }
        let colours = vec![[1.0f32; 4]; at.len()];
        Mesh::new(PrimitiveTopology::PointList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
    }

    fn values(mesh: &Mesh, which: bevy::mesh::MeshVertexAttribute) -> Vec<Vec3> {
        match mesh.attribute(which) {
            Some(VertexAttributeValues::Float32x3(v)) => v.iter().map(|v| Vec3::from(*v)).collect(),
            _ => panic!("no such numbers"),
        }
    }

    #[test]
    fn dents_go_in_and_no_deeper_than_they_may() {
        let whole = sheet();
        let mut mesh = whole.clone();
        let hit = |speed| {
            Dent::new(&Knock {
                at: Vec3::new(0.5, 0.5, -2.0),
                push: Vec3::Z,
                speed,
            })
        };
        let (mut deepest, mut shading) = (vec![], vec![]);
        for speed in [3.0, 12.0, 25.0, 25.0, 25.0] {
            bend_mesh(&mut mesh, &whole, &[hit(speed)], Vec3::ZERO);
            let now = values(&mesh, Mesh::ATTRIBUTE_POSITION);
            let was = values(&whole, Mesh::ATTRIBUTE_POSITION);
            let far = |(a, b): (&Vec3, &Vec3)| a.distance(*b);
            deepest.push(now.iter().zip(&was).map(far).fold(0.0, f32::max));
            // The other end of it doesn't notice.
            assert_eq!(now[0], was[0]);
            // The light falls on it as its new shape says.
            let normals = values(&mesh, Mesh::ATTRIBUTE_NORMAL);
            let (mut alike, mut count) = (0.0, 0.0);
            for i in 1..39 {
                for k in 1..19 {
                    let at = |i: usize, k: usize| now[i * 20 + k];
                    let up = at(i, k + 1) - at(i, k - 1);
                    let along = at(i + 1, k) - at(i - 1, k);
                    let n = normals[i * 20 + k];
                    assert!((n.length() - 1.0).abs() < 1e-3);
                    alike += n.dot(up.cross(along).normalize());
                    count += 1.0;
                }
            }
            shading.push(alike / count);
        }
        println!("deepest after each knock: {deepest:.3?} m, shading right: {shading:.3?}");
        // Each dent starts from the last one's light, so it drifts a little where all is crumpled.
        assert!(shading[1] > 0.95 && shading[4] > 0.75);
        assert!(deepest[0] > 0.02 && deepest[0] < 0.08);
        assert!(deepest[1] > 0.15 && deepest[4] <= DEEPEST + 1e-4);
    }
}
