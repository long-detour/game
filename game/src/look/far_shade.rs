//! The sun's far shadow map is drawn every second frame only. It reaches from where the near one
//! ends to 160 m and holds most of the trees we see, but nothing in it moves fast: the sun hardly
//! does, and the trees sway by less than one of its pixels. In between, the one drawn before is used
//! again, seen from where it was drawn, so a shadow stays where it is. The near one, with your car in
//! it, is new in every frame. `?try=eachshade` draws both every time.

use bevy::{
    light::{Cascades, SimulationLightSystems, cascade::Cascade},
    prelude::*,
};

pub struct FarShadePlugin;

impl Plugin for FarShadePlugin {
    fn build(&self, app: &mut App) {
        if super::leaves_out("eachshade") {
            return;
        }
        app.add_systems(
            PostUpdate,
            keep.after(SimulationLightSystems::UpdateDirectionalLightCascades)
                .before(SimulationLightSystems::UpdateLightFrusta),
        );
    }
}

/// What the camera's far maps were drawn with last, and whether they've been used again since.
#[derive(Default)]
struct Last {
    far: Vec<Cascade>,
    again: bool,
}

fn keep(
    camera: Single<Entity, With<crate::camera::MainCamera>>,
    mut suns: Query<&mut Cascades>,
    mut last: Local<Last>,
) {
    for mut sun in &mut suns {
        if let Some([_, far @ ..]) = sun.cascades.get_mut(&*camera).map(Vec::as_mut_slice)
            && !far.is_empty()
        {
            last.step(far);
        }
    }
}

impl Last {
    fn step(&mut self, far: &mut [Cascade]) {
        // Another setting, or the camera has jumped: what was drawn doesn't reach there.
        let fits = self.far.len() == far.len()
            && self.far.iter().zip(&*far).all(|(was, now)| {
                let moved = was.world_from_cascade.w_axis - now.world_from_cascade.w_axis;
                was.texel_size == now.texel_size && moved.length() < 6.0
            });
        self.again = fits && !self.again;
        if self.again {
            far.clone_from_slice(&self.far);
        } else {
            self.far = far.to_vec();
            for map in &mut self.far {
                map.keep = true;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: f32, texel_size: f32) -> [Cascade; 1] {
        [Cascade {
            world_from_cascade: Mat4::from_translation(Vec3::X * x),
            texel_size,
            ..default()
        }]
    }

    #[test]
    fn every_second_frame_keeps_what_was_drawn_unless_we_jump() {
        let mut last = Last::default();
        let mut step = |x, texel| {
            let mut now = at(x, texel);
            last.step(&mut now);
            (now[0].world_from_cascade.w_axis.x, now[0].keep)
        };
        assert_eq!(step(0.0, 1.0), (0.0, false));
        assert_eq!(step(0.7, 1.0), (0.0, true));
        assert_eq!(step(1.4, 1.0), (1.4, false));
        assert_eq!(step(90.0, 1.0), (90.0, false));
        assert_eq!(step(90.0, 2.0), (90.0, false));
        assert_eq!(step(90.5, 2.0), (90.0, true));
    }
}
