//! Sparks, where metal scrapes along metal or along the road.

use crate::{
    camera::MainCamera,
    drive::Drive,
    glow::{Glow, GlowPlugin, shape},
};
use bevy::{camera::visibility::NoFrustumCulling, light::NotShadowCaster, prelude::*};

pub struct SparksPlugin;

impl Plugin for SparksPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(GlowPlugin)
            .init_resource::<Sparks>()
            .add_systems(Startup, spawn)
            .add_systems(PostUpdate, fly.before(TransformSystems::Propagate));
    }
}

const MOST: usize = 240;

#[derive(Clone, Copy, Default)]
struct Spark {
    at: Vec3,
    going: Vec3,
    /// Seconds left.
    left: f32,
    /// The road's height where it began.
    floor: f32,
    /// From the exhaust: soon out, and it stays by the car.
    short: bool,
}

#[derive(Resource)]
pub struct Sparks {
    all: [Spark; MOST],
    next: usize,
    due: f32,
    seed: u32,
}

impl Default for Sparks {
    fn default() -> Self {
        Self {
            all: [Spark::default(); MOST],
            next: 0,
            due: 0.0,
            seed: 3,
        }
    }
}

impl Sparks {
    /// Some fly off at `at`, on average `count` of them. `going` is how fast the metal moves there.
    pub fn throw(&mut self, at: Vec3, going: Vec3, floor: f32, count: f32) {
        self.due += count;
        while self.due >= 1.0 {
            self.due -= 1.0;
            let aside = Vec3::new(self.random(), self.random() * 0.8 + 0.5, self.random());
            let fast = 0.55 + 0.6 * self.random();
            let left = 0.55 + 0.6 * self.random();
            self.keep(Spark {
                at: at + aside * 0.08,
                going: going * fast + aside * (1.5 + 0.22 * going.length()),
                left,
                floor,
                short: false,
            });
        }
    }

    /// One flies off with a flame from the exhaust, within half a metre of it. `car` is how fast that
    /// goes, and `out` which way the pipe points.
    pub fn pop(&mut self, at: Vec3, car: Vec3, out: Vec3, floor: f32) {
        let aside = Vec3::new(self.random(), self.random() + 0.2, self.random());
        let going = car + out * (2.0 + 2.0 * self.random()) + aside * 5.0;
        let left = 0.14 + 0.1 * self.random();
        self.keep(Spark {
            at: at + aside * 0.06,
            going,
            left,
            floor,
            short: true,
        });
    }

    fn keep(&mut self, spark: Spark) {
        self.all[self.next] = spark;
        self.next = (self.next + 1) % MOST;
    }

    /// From -0.5 to 0.5.
    fn random(&mut self) -> f32 {
        self.seed = self
            .seed
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        (self.seed >> 16) as f32 / 65_535.0 - 0.5
    }
}

#[derive(Component)]
struct SparkMesh;

fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut glows: ResMut<Assets<Glow>>,
) {
    let corners = MOST * 3;
    let mesh = shape(
        vec![[0.0; 3]; corners],
        vec![[0.0; 4]; corners],
        (0..corners as u32).collect(),
    );
    commands.spawn((
        SparkMesh,
        Mesh3d(meshes.add(mesh)),
        MeshMaterial3d(glows.add(Glow {
            colour: LinearRgba::WHITE,
        })),
        NoFrustumCulling,
        NotShadowCaster,
        Transform::default(),
        // Lightning has the same shader, and has made it ready.
        Visibility::Hidden,
    ));
}

/// Each is a thin streak along its way, white-hot at first and red at the end.
fn fly(
    time: Res<Time>,
    drive: Res<Drive>,
    camera: Single<&Transform, With<MainCamera>>,
    mut sparks: ResMut<Sparks>,
    drawn: Single<(&Mesh3d, &mut Visibility), With<SparkMesh>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let (mesh, mut visible) = drawn.into_inner();
    let dt = time.delta_secs().min(0.05);
    let any = sparks.all.iter().any(|spark| spark.left > 0.0);
    visible.set_if_neq(if any {
        Visibility::Visible
    } else {
        Visibility::Hidden
    });
    if !any || dt == 0.0 {
        return;
    }
    let mut positions = vec![[0.0f32; 3]; MOST * 3];
    let mut colours = vec![[0.0f32; 4]; MOST * 3];
    let eye = camera.translation;
    for (i, spark) in sparks.all.iter_mut().enumerate() {
        if spark.left <= 0.0 {
            continue;
        }
        spark.left -= dt;
        spark.going.y -= 9.81 * dt;
        spark.going *= 1.0 - 0.8 * dt;
        spark.at += spark.going * dt;
        if spark.at.y < spark.floor && spark.going.y < 0.0 {
            spark.at.y = spark.floor;
            spark.going.y *= -0.45;
        }
        // As the eye sees it, from a car that moves along with it.
        let (follows, soon) = if spark.short { (1.0, 0.1) } else { (0.6, 0.5) };
        let streak = (spark.going - drive.car.vel * follows) * 0.030;
        let to = spark.at - eye;
        let wide = streak.cross(to).normalize_or(Vec3::Y) * (0.003 + 0.0005 * to.length());
        let heat = (spark.left / soon).clamp(0.0, 1.0);
        let glow = [9.0 * heat, 4.2 * heat * heat, 1.3 * heat.powi(3), 1.0];
        let k = i * 3;
        positions[k] = (spark.at + wide).to_array();
        positions[k + 1] = (spark.at - wide).to_array();
        positions[k + 2] = (spark.at - streak).to_array();
        (colours[k], colours[k + 1]) = (glow, glow);
    }
    if let Some(mut mesh) = meshes.get_mut(&mesh.0) {
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
    }
}
