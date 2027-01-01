//! Leaves out of each of the sun's shadow maps what can't cast a shadow on anything in view.
//!
//! Bevy draws into a map whatever is in a square box round the part of the view it's for. With a low
//! sun most of that box is beside, above or below what you see. Looking from the sun, a thing shades
//! only what it covers: if it covers nothing of what's in view, its shadow can't be seen either.
//! And while there's no sun, under a storm or between sunset and moonrise, nothing casts any.

use super::{Weather, sky::sun_direction};
use crate::{camera::MainCamera, world::TheRoad};
use bevy::{
    camera::{
        primitives::Aabb,
        visibility::{CascadesVisibleEntities, NoFrustumCulling},
    },
    light::{CascadeShadowConfig, SimulationLightSystems},
    prelude::*,
};

pub struct CastersPlugin;

impl Plugin for CastersPlugin {
    fn build(&self, app: &mut App) {
        if !super::leaves_out("allcasters") {
            app.add_systems(
                PostUpdate,
                leave_out.after(SimulationLightSystems::CheckLightVisibility),
            );
        }
    }
}

/// Metres round a thing that count as its own: leaves sway, and a shadow has a soft edge.
const ROOM: f32 = 1.5;
/// Shadows are seen from the lowest ground in view up to the tops of the trees on the highest.
const TALLEST: f32 = 32.0;
const DEEPER: f32 = 8.0;

/// With less light than this from the sun or the moon a shadow can't be told from none. The evening sun has 8.6.
const DARK: f32 = 1e-4;

fn leave_out(
    weather: Res<Weather>,
    eye: Single<(Entity, &GlobalTransform, &Projection), With<MainCamera>>,
    road: Res<TheRoad>,
    things: Query<(&Aabb, &GlobalTransform), Without<NoFrustumCulling>>,
    mut suns: Query<(&CascadeShadowConfig, &mut CascadesVisibleEntities)>,
) {
    let (view, place, projection) = eye.into_inner();
    let dark = weather.sun().max_element() < DARK;
    for (maps, mut casters) in &mut suns {
        let Some(casters) = casters.entities.get_mut(&view) else {
            continue;
        };
        if dark {
            casters.iter_mut().for_each(|map| map.entities.clear());
            continue;
        }
        let mut from = maps.minimum_distance;
        for (casters, &to) in casters.iter_mut().zip(&maps.bounds) {
            let corners = projection.get_frustum_corners(-from, -to);
            let corners = corners.map(|p| place.affine().transform_point3a(p).into());
            let seen = Seen::from_the_sun(&between_ground_and_treetops(corners, &road));
            casters.entities.retain(|&thing| {
                things
                    .get(thing)
                    .map_or(true, |(aabb, at)| seen.touches(aabb, at))
            });
            from = to * (1.0 - maps.overlap_proportion);
        }
    }
}

/// The corners of what's in view, without what's under the ground or up in the sky.
fn between_ground_and_treetops(corners: [Vec3; 8], road: &TheRoad) -> Vec<Vec3> {
    let (mut low, mut high) = (f32::MAX, f32::MIN);
    for i in 0..4 {
        for k in 0..4 {
            let (side, far) = (i as f32 / 3.0, k as f32 / 3.0);
            let near = corners[2].lerp(corners[0], side);
            let at = near.lerp(corners[6].lerp(corners[4], side), far);
            let ground = road.0.height(at.x, at.z);
            (low, high) = (low.min(ground), high.max(ground));
        }
    }
    within(corners, low - DEEPER, high + TALLEST)
}

/// The corners of the part of it between two heights.
fn within(corners: [Vec3; 8], low: f32, high: f32) -> Vec<Vec3> {
    let mut all: Vec<Vec3> = corners
        .into_iter()
        .filter(|p| (low..=high).contains(&p.y))
        .collect();
    for i in 0..4 {
        let edges = [(i, (i + 1) % 4), (i + 4, (i + 1) % 4 + 4), (i, i + 4)];
        for (a, b) in edges.map(|(a, b)| (corners[a], corners[b])) {
            for level in [low, high] {
                if (a.y - level) * (b.y - level) < 0.0 {
                    all.push(a.lerp(b, (level - a.y) / (b.y - a.y)));
                }
            }
        }
    }
    all
}

/// What's in view as the sun sees it: a flat shape without hollows, its corners in a ring.
struct Seen {
    ring: Vec<Vec2>,
    right: Vec3,
    up: Vec3,
}

impl Seen {
    fn from_the_sun(corners: &[Vec3]) -> Self {
        let sun = sun_direction().normalize();
        let right = Vec3::Y.cross(sun).normalize();
        let up = sun.cross(right);
        let mut flat: Vec<Vec2> = corners
            .iter()
            .map(|p| Vec2::new(p.dot(right), p.dot(up)))
            .collect();
        flat.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
        let mut ring = half_ring(flat.iter());
        ring.extend(half_ring(flat.iter().rev()));
        Self { ring, right, up }
    }

    /// Whether any of it is behind this box, seen from the sun.
    fn touches(&self, aabb: &Aabb, at: &GlobalTransform) -> bool {
        let at = at.affine();
        let middle = at.transform_point3a(aabb.center);
        let middle = Vec2::new(middle.dot(self.right.into()), middle.dot(self.up.into()));
        let sides = [0, 1, 2].map(|i| at.matrix3.col(i) * aabb.half_extents[i]);
        let sides = sides.map(|s| Vec2::new(s.dot(self.right.into()), s.dot(self.up.into())));
        self.ring.iter().enumerate().all(|(i, &a)| {
            let b = self.ring[(i + 1) % self.ring.len()];
            // To the right of a side of a ring that goes round to the left is outside.
            let outward = (a - b).perp().normalize_or_zero();
            let reach: f32 = sides.iter().map(|s| s.dot(outward).abs()).sum();
            (middle - a).dot(outward) <= reach + ROOM
        })
    }
}

/// The lower half of the ring round points that come from left to right, or the upper one from
/// right to left, without its last corner.
fn half_ring<'a>(points: impl Iterator<Item = &'a Vec2>) -> Vec<Vec2> {
    let mut ring: Vec<Vec2> = vec![];
    for &p in points {
        while let [.., a, b] = ring[..]
            && (b - a).perp_dot(p - b) <= 0.0
        {
            ring.pop();
        }
        ring.push(p);
    }
    ring.pop();
    ring
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_without_sun_or_moon_it_is_dark() {
        let dark = |night, cloud| {
            let weather = Weather {
                night,
                cloud,
                ..default()
            };
            weather.sun().max_element() < DARK
        };
        assert!(dark(0.0, 1.0) && dark(1.0, 1.0) && dark(0.5, 0.0));
        assert!(!dark(0.0, 0.0) && !dark(0.35, 0.3) && !dark(1.0, 0.0) && !dark(0.0, 0.95));
    }

    /// Whatever shades a place in view has to stay, wherever it stands.
    #[test]
    fn what_shades_something_in_view_stays() {
        let eye = Transform::from_xyz(3.0, 2.0, -20.0);
        let lens = Projection::default();
        let mut left_out = 0;
        for turn in 0..12 {
            let eye = eye.with_rotation(Quat::from_rotation_y(
                turn as f32 * std::f32::consts::FRAC_PI_6,
            ));
            let corners = lens.get_frustum_corners(-36.0, -160.0);
            let corners = corners.map(|p| eye.transform_point(p.into()));
            let seen = Seen::from_the_sun(&within(corners, -8.0, 32.0));
            let inside = |p: Vec3| {
                let p = eye.to_matrix().inverse().transform_point3(p);
                let (far, up) = (-p.z, (std::f32::consts::FRAC_PI_8).tan());
                (36.0..160.0).contains(&far) && p.y.abs() < far * up && p.x.abs() < far * up
            };
            let sun = sun_direction().normalize();
            for i in 0..1200 {
                let (x, z) = (
                    (i % 40) as f32 * 12.0 - 234.0,
                    (i / 40) as f32 * 14.0 - 210.0,
                );
                let thing = Vec3::new(x, 1.0, z);
                let shades = (0..800).any(|k| {
                    let p = thing - sun * k as f32 * 0.5;
                    (-8.0..32.0).contains(&p.y) && inside(p)
                });
                let small = Aabb::from_min_max(Vec3::splat(-0.1), Vec3::splat(0.1));
                let stays = seen.touches(&small, &GlobalTransform::from_translation(thing));
                assert!(stays || !shades, "{thing} shades something, turn {turn}");
                left_out += usize::from(!stays);
            }
        }
        // Half of all, or it's not worth the trouble.
        assert!(left_out > 7000, "only {left_out} of 14400 left out");
    }
}
