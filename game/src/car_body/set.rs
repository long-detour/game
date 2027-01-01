//! The meshes of one kind of car, and how they're put on it.

use super::{
    coupe::{BUMPERS, Shapes},
    hazard::blinker,
    paint::Paints,
    parts::Material,
    shape::Shape,
    simple::shadow,
};
use crate::{
    dents::{Bumper, Lamp, Metal, Skin},
    look::{GlassMaterial, ONLY_SHADOWS},
};
use bevy::{camera::visibility::RenderLayers, light::NotShadowCaster, prelude::*};
use std::f32::consts::PI;

/// The meshes of one car, with what they're made of.
pub struct Set {
    pub paint: Handle<Mesh>,
    /// Chrome, seats and seams.
    pub fixed: Vec<(Handle<Mesh>, Material)>,
    pub lens: (Handle<Mesh>, Material),
    pub glass: (Handle<Mesh>, Handle<GlassMaterial>),
    /// Glass and bulbs.
    pub tail: [Handle<Mesh>; 2],
    pub amber: Handle<Mesh>,
    pub wheel: [(Handle<Mesh>, Material); 2],
    /// The rear ones, where they're others.
    pub rear: Option<[(Handle<Mesh>, Material); 2]>,
    /// Front and rear.
    pub bumpers: [(Handle<Mesh>, Material); 2],
    /// Seen by the sun only.
    shadow: (Handle<Mesh>, Material),
}

/// A mesh and what it's made of.
#[derive(Clone)]
pub enum Look {
    Metal(Handle<Mesh>, Material),
    Glass(Handle<Mesh>, Handle<GlassMaterial>),
}

impl Look {
    pub fn on(&self, entity: &mut EntityCommands) {
        match self.clone() {
            Look::Metal(mesh, made_of) => entity.insert((Mesh3d(mesh), MeshMaterial3d(made_of))),
            Look::Glass(mesh, made_of) => entity.insert((Mesh3d(mesh), MeshMaterial3d(made_of))),
        };
    }
}

impl Set {
    /// Those that change when a door opens.
    pub fn skins(&self) -> [Handle<Mesh>; 4] {
        let [chrome, matte] = [0, 1].map(|i| self.fixed[i].0.clone());
        [self.paint.clone(), matte, chrome, self.glass.0.clone()]
    }

    pub fn new(
        shapes: &Shapes,
        wheel: &(Shape, Shape),
        paints: &Paints,
        [lens, matte]: [&Material; 2],
        mut add: impl FnMut(&Shape) -> Handle<Mesh>,
    ) -> Self {
        let (tyre, rim) = wheel;
        let chrome = &paints.chrome;
        let dull = shapes.dull();
        let mut fixed = vec![
            (add(&shapes.chrome), chrome.clone()),
            (add(&dull), matte.clone()),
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
            rear: None,
            bumpers: [0, 1].map(|i| (add(&shapes.bumpers[i]), chrome.clone())),
            shadow: (add(&shadow(shapes, wheel)), matte.clone()),
        }
    }

    /// `yours` has doors that open.
    pub fn body(
        &self,
        car: &mut ChildSpawnerCommands,
        (paint, amber): (&Material, &Material),
        yours: bool,
    ) {
        let mut part = |mesh: &Handle<Mesh>, material: &Material, at: Vec3| {
            car.spawn((
                Metal,
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(at),
                NotShadowCaster,
            ))
            .id()
        };
        let mut skins = vec![(part(&self.paint, paint, Vec3::ZERO), 0)];
        // Chrome, matte, and what a coupe hasn't got.
        for ((mesh, material), which) in self.fixed.iter().zip([2, 1, usize::MAX]) {
            skins.push((part(mesh, material, Vec3::ZERO), which));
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
        let (shadow, material) = self.shadow.clone();
        car.spawn((
            Metal,
            Mesh3d(shadow),
            MeshMaterial3d(material),
            RenderLayers::layer(ONLY_SHADOWS),
        ));
        car.spawn(blinker(&self.amber, amber));
        car.spawn((
            Lamp,
            Metal,
            NotShadowCaster,
            Mesh3d(self.lens.0.clone()),
            MeshMaterial3d(self.lens.1.clone()),
        ));
        let glass = car
            .spawn((
                Metal,
                Mesh3d(self.glass.0.clone()),
                MeshMaterial3d(self.glass.1.clone()),
                NotShadowCaster,
            ))
            .id();
        if yours {
            skins.push((glass, 3));
            for (entity, which) in skins {
                car.commands().entity(entity).insert(Skin(which));
            }
        }
    }

    pub fn wheel(&self, wheel: &mut ChildSpawnerCommands, i: usize) {
        // The rim's face looks right; on the left it is turned round.
        let turn = if i.is_multiple_of(2) { PI } else { 0.0 };
        let side = Transform::from_rotation(Quat::from_rotation_y(turn));
        let own = self.rear.as_ref().filter(|_| i >= 2);
        for (mesh, material) in own.unwrap_or(&self.wheel) {
            wheel.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                side,
                NotShadowCaster,
            ));
        }
    }
}
