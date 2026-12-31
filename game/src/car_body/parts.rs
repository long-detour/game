//! What every car is put together from, yours and the others'.

use super::{
    camper,
    coupe::{self, BUMPERS, Shapes},
    ends,
    hazard::blinker,
    paint::{self, BULBS, GLASS, LENS_GLOW, PAINTS, Paints, TAIL_GLOW},
    shape::Shape,
    simple::{beam_mesh, ghost_mesh, shade_mesh, whole},
};
use crate::{
    dents::{Bumper, Lamp, Metal},
    drivers::{DRIVERS, Place, who},
    look::{Bends, CarMaterial, GlassMaterial},
};
use bevy::{light::NotShadowCaster, prelude::*};
use std::f32::consts::PI;

/// How coarse the others are near you, metres.
const CLOSE_BY: f32 = 0.035;

pub type Material = Handle<CarMaterial>;
/// On the road under it, and never bent.
type Flat = Handle<StandardMaterial>;

/// The meshes of one car, with what they're made of.
pub struct Set {
    paint: Handle<Mesh>,
    /// Chrome, seats and seams.
    fixed: Vec<(Handle<Mesh>, Material)>,
    lens: (Handle<Mesh>, Material),
    glass: (Handle<Mesh>, Handle<GlassMaterial>),
    /// Glass and bulbs.
    pub tail: [Handle<Mesh>; 2],
    amber: Handle<Mesh>,
    wheel: [(Handle<Mesh>, Material); 2],
    /// Front and rear.
    bumpers: [(Handle<Mesh>, Material); 2],
}

/// What every car is put together from, yours and the others'.
#[derive(Resource)]
pub struct Parts {
    pub yours: Set,
    /// Its rear window on the left, which goes down.
    quarter: Handle<Mesh>,
    /// Coupe and camper.
    theirs: [Set; 2],
    /// Everybody in `DRIVERS`, at the wheel of each.
    drivers: [Vec<Handle<Mesh>>; 2],
    pub paints: Paints,
    shade: (Handle<Mesh>, Flat),
    /// The light of the others' headlamps on the road.
    beam: (Handle<Mesh>, Flat),
    ghost: (Handle<Mesh>, Flat),
    /// The whole car as one mesh for each paint, and its lamps: for far away.
    far: [Vec<Handle<Mesh>>; 2],
    far_material: Material,
    far_lens: Handle<Mesh>,
    far_bulbs: Handle<Mesh>,
}

/// Which of `theirs` it is.
pub fn kind(looks: u32) -> usize {
    usize::from(::traffic::camper(looks))
}

/// Another car on the road, near enough to have wheels that turn.
#[derive(Component)]
pub struct OtherWheel(pub usize);

/// Whoever drives another car.
#[derive(Component)]
pub struct OtherDriver;

/// Tail lamps of another car: `lamp` is 0 for the glass, 1 for the bulbs.
#[derive(Component)]
pub struct OtherLamp(pub usize);

impl Parts {
    pub fn new(
        paints: Paints,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<CarMaterial>,
        plain: &mut Assets<StandardMaterial>,
        bends: &Bends,
    ) -> Self {
        let (mut coupe, mut camper) = (coupe::build(), camper::build());
        // In yours, the wheel is a part of its own: see seat.rs. Whoever drives is in you.rs.
        let yours = coupe.clone();
        coupe.matte.join(&yours.wheel);
        coupe.glass.join(&yours.quarter);
        let wheel = ends::wheel();
        let places = [Place::coupe(0.0), Place::camper()];
        let drivers = places.each_ref().map(|place| {
            let mut add = |by| meshes.add(place.taken(by).mesh());
            DRIVERS.iter().map(&mut add).collect()
        });
        let theirs = [&coupe, &camper].map(|shapes| {
            Set::new(shapes, &wheel, &paints, &paints.lens, |shape| {
                meshes.add(shape.simpler(CLOSE_BY).mesh())
            })
        });
        // From far away they are a part of the car.
        coupe.matte.join(&places[0].taken(&DRIVERS[0]));
        camper.matte.join(&places[1].taken(&DRIVERS[3]));
        let kinds = [&coupe, &camper];
        Self {
            quarter: meshes.add(yours.quarter.clone().mesh()),
            drivers,
            yours: Set::new(&yours, &wheel, &paints, &paints.your_lens, |shape| {
                meshes.add(shape.clone().mesh())
            }),
            theirs,
            far: kinds.map(|shapes| {
                let colour = |&(r, g, b): &(f32, f32, f32)| Color::srgb(r, g, b);
                PAINTS[1..]
                    .iter()
                    .map(|paint| meshes.add(whole(shapes, &wheel, colour(paint))))
                    .collect()
            }),
            far_material: materials.add(bends.on(StandardMaterial {
                perceptual_roughness: 0.4,
                ..default()
            })),
            far_bulbs: meshes.add(coupe.bulbs.simpler(0.03).mesh()),
            far_lens: meshes.add(coupe.lens.simpler(0.05).mesh()),
            beam: (meshes.add(beam_mesh()), plain.add(paint::beam())),
            // Of the same kind as the shade, so there is no other shader to get ready.
            ghost: (
                meshes.add(ghost_mesh(&coupe, &wheel)),
                plain.add(paint::shade()),
            ),
            shade: (meshes.add(shade_mesh()), plain.add(paint::shade())),
            paints,
        }
    }

    /// Fills an empty entity with all of a car, `looks` choosing its paint.
    pub fn near(&self, car: &mut ChildSpawnerCommands, looks: u32) {
        let paint = &self.paints.all[1 + looks as usize % (PAINTS.len() - 1)];
        let theirs = &self.theirs[kind(looks)];
        theirs.body(car, paint, &self.paints.amber);
        car.spawn((
            OtherDriver,
            Metal,
            NotShadowCaster,
            Mesh3d(self.drivers[kind(looks)][who(looks)].clone()),
            MeshMaterial3d(self.paints.matte.clone()),
        ));
        for i in 0..2 {
            car.spawn((
                OtherLamp(i),
                Lamp,
                Metal,
                Mesh3d(theirs.tail[i].clone()),
                MeshMaterial3d(self.paints.tail[i][0].clone()),
            ));
        }
        for i in 0..4 {
            car.spawn((OtherWheel(i), Transform::default(), Visibility::default()))
                .with_children(|wheel| theirs.wheel(wheel, i));
        }
    }

    /// The same in three pieces, without moving parts.
    pub fn far(&self, car: &mut ChildSpawnerCommands, looks: u32) {
        let far = &self.far[kind(looks)];
        let mesh = &far[looks as usize % far.len()];
        car.spawn((
            Metal,
            Mesh3d(mesh.clone()),
            MeshMaterial3d(self.far_material.clone()),
        ));
        car.spawn(blinker(&self.theirs[kind(looks)].amber, &self.paints.amber));
        for (mesh, material) in [
            (&self.far_lens, &self.paints.lens),
            (&self.far_bulbs, &self.paints.tail[1][0]),
        ] {
            car.spawn((
                Lamp,
                Metal,
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                NotShadowCaster,
            ));
        }
    }

    /// The window of yours that goes down.
    pub fn quarter(&self) -> impl Bundle {
        (
            Metal,
            Mesh3d(self.quarter.clone()),
            MeshMaterial3d(self.yours.glass.1.clone()),
            NotShadowCaster,
        )
    }

    pub fn lamp(&self, lamp: usize, braking: bool) -> Material {
        self.paints.tail[lamp][usize::from(braking)].clone()
    }

    /// Lights the others' lamps for the night, 0 to 1, and all tail lamps with them.
    pub fn light(
        &self,
        materials: &mut Assets<CarMaterial>,
        plain: &mut Assets<StandardMaterial>,
        night: f32,
    ) {
        let mut glow = |material: &Material, glow: LinearRgba| {
            if let Some(mut material) = materials.get_mut(material) {
                material.base.emissive = glow;
            }
        };
        let on = (night / 0.5).clamp(0.0, 1.0);
        glow(&self.paints.lens, LENS_GLOW * (0.7 + 40.0 * on));
        for (lamp, idle, lit) in [(0, GLASS[0], 0.35), (1, BULBS[0], 3.0)] {
            glow(
                &self.paints.tail[lamp][0],
                TAIL_GLOW * (idle + (lit - idle) * on),
            );
        }
        if let Some(mut beam) = plain.get_mut(&self.beam.1) {
            beam.base_color = Color::linear_rgb(0.20 * on, 0.165 * on, 0.11 * on);
        }
    }

    pub fn beam(&self) -> impl Bundle {
        (
            Mesh3d(self.beam.0.clone()),
            MeshMaterial3d(self.beam.1.clone()),
            NotShadowCaster,
        )
    }

    pub fn ghost(&self) -> impl Bundle {
        (
            Mesh3d(self.ghost.0.clone()),
            MeshMaterial3d(self.ghost.1.clone()),
            NotShadowCaster,
        )
    }

    /// Fades the ghost near you, and says whether anything of it is left at this many metres.
    pub fn fade_ghost(&self, plain: &mut Assets<StandardMaterial>, far: f32) -> bool {
        // In steps, so that it's sent to the graphics card a few times and not in every frame.
        let clear = (((far - 3.0) / 9.0).clamp(0.0, 1.0) * 24.0).round() / 24.0 * 0.6;
        let colour = Color::srgba(0.70, 0.88, 1.0, clear);
        let same = |material: &StandardMaterial| material.base_color == colour;
        if !plain.get(&self.ghost.1).is_some_and(same)
            && let Some(mut material) = plain.get_mut(&self.ghost.1)
        {
            material.base_color = colour;
        }
        clear > 0.0
    }

    pub fn shade(&self) -> impl Bundle {
        (
            Mesh3d(self.shade.0.clone()),
            MeshMaterial3d(self.shade.1.clone()),
            NotShadowCaster,
        )
    }
}

impl Set {
    fn new(
        shapes: &Shapes,
        (tyre, rim): &(Shape, Shape),
        paints: &Paints,
        lens: &Material,
        mut add: impl FnMut(&Shape) -> Handle<Mesh>,
    ) -> Self {
        let (chrome, matte) = (&paints.chrome, &paints.matte);
        let mut fixed = vec![
            (add(&shapes.chrome), chrome.clone()),
            (add(&shapes.matte), matte.clone()),
        ];
        if !shapes.cream.positions.is_empty() {
            fixed.push((add(&shapes.cream), paints.cream.clone()));
        }
        Self {
            paint: add(&shapes.paint),
            fixed,
            lens: (add(&shapes.lens), lens.clone()),
            glass: (add(&shapes.glass), paints.glass.clone()),
            tail: [add(&shapes.tail), add(&shapes.bulbs)],
            amber: add(&shapes.amber),
            wheel: [(add(tyre), matte.clone()), (add(rim), chrome.clone())],
            bumpers: [0, 1].map(|i| (add(&shapes.bumpers[i]), chrome.clone())),
        }
    }

    pub fn body(&self, car: &mut ChildSpawnerCommands, paint: &Material, amber: &Material) {
        let mut part = |mesh: &Handle<Mesh>, material: &Material, at: Vec3| {
            car.spawn((
                Metal,
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(at),
            ))
            .id()
        };
        part(&self.paint, paint, Vec3::ZERO);
        for (mesh, material) in &self.fixed {
            part(mesh, material, Vec3::ZERO);
        }
        let bumpers = [0, 1].map(|end| {
            let (mesh, material) = &self.bumpers[end];
            (part(mesh, material, BUMPERS[end]), end)
        });
        for (entity, end) in bumpers {
            car.commands()
                .entity(entity)
                .insert(Bumper(end, BUMPERS[end]));
        }
        car.spawn(blinker(&self.amber, amber));
        car.spawn((
            Lamp,
            Metal,
            Mesh3d(self.lens.0.clone()),
            MeshMaterial3d(self.lens.1.clone()),
        ));
        car.spawn((
            Metal,
            Mesh3d(self.glass.0.clone()),
            MeshMaterial3d(self.glass.1.clone()),
            NotShadowCaster,
        ));
    }

    pub fn wheel(&self, wheel: &mut ChildSpawnerCommands, i: usize) {
        // The rim's face looks right; on the left it is turned round.
        let turn = if i.is_multiple_of(2) { PI } else { 0.0 };
        let side = Transform::from_rotation(Quat::from_rotation_y(turn));
        for (mesh, material) in &self.wheel {
            wheel.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()), side));
        }
    }
}
