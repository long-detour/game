//! HALFWAY, a café beside the road: somewhere to go in, sit down at the counter and have a coffee.
//! It stands wherever a mile has a `Kind::Cafe`. The floor plan is in `crates/road/src/cafe.rs`,
//! what it looks like in `cafe/house.rs`, and whoever runs it in `cafe/keeper.rs`.

mod guest;
mod house;
mod keeper;
mod sign;

use self::{
    guest::{GUESTS, Table},
    house::BAR,
    keeper::Keeper,
};
use crate::{
    drive::{Drive, DriveSet},
    look::Weather,
    person::{
        self, Held, Person, Skin,
        seen::looks,
        talk::{self, Talk},
    },
    shot::Shot,
    sound::Around,
    traffic::Others,
    walk::Walk,
    world::TheRoad,
};
use bevy::{camera::visibility::NoFrustumCulling, light::NotShadowCaster, prelude::*};
use road::{
    Kind, Road,
    cafe::{DEEP, HALF, STOOLS, TABLES},
};

pub struct CafePlugin;

impl Plugin for CafePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Cafe>()
            .add_systems(Startup, build)
            .add_systems(
                Update,
                (open, serve, light)
                    .chain()
                    .after(DriveSet)
                    .before(talk::speak),
            );
    }
}

/// How much higher one sits on a stool than on a log, metres.
const STOOL: f32 = 0.27;
/// On a bench at a table.
const BENCH: f32 = 0.17;

#[derive(Resource, Default)]
pub struct Cafe {
    /// Below each stool, and then each free bench, as high as a log would have to stand there.
    pub seats: Vec<Vec3>,
    mile: Option<i64>,
    keeper: Keeper,
    table: Table,
}

/// All of it, moved to where it's needed.
#[derive(Resource)]
struct House {
    whole: Entity,
    keeper: Person,
    guest: Person,
    /// Everybody in `GUESTS`.
    guests: Vec<Handle<Mesh>>,
    cup: Entity,
    lit: [Handle<StandardMaterial>; 2],
}

/// The café in this mile: where it stands, and how it's turned.
fn place(road: &Road, mile: i64) -> Option<Transform> {
    let placed = road.placed(mile);
    let prop = placed.props().iter().find(|p| p.kind == Kind::Cafe)?;
    let turn = Quat::from_rotation_y(prop.yaw);
    Some(Transform::from_translation(placed.origin + prop.pos).with_rotation(turn))
}

/// Lumens: of the lamps inside, and before the door.
const INSIDE: f32 = 3.4e5;
const OUTSIDE: f32 = 3.0e5;

/// Whose light it is.
#[derive(Component)]
struct Shines(f32);

/// What it's all made of.
struct Stuff {
    plain: Handle<StandardMaterial>,
    glass: Handle<StandardMaterial>,
    lamp: Handle<StandardMaterial>,
    sign: Handle<StandardMaterial>,
}

impl Stuff {
    fn new(images: &mut Assets<Image>, materials: &mut Assets<StandardMaterial>) -> Self {
        let picture = images.add(sign::picture());
        Self {
            plain: materials.add(StandardMaterial {
                perceptual_roughness: 0.7,
                reflectance: 0.3,
                ..default()
            }),
            glass: materials.add(StandardMaterial {
                base_color: Color::srgba(0.75, 0.85, 0.9, 0.10),
                alpha_mode: AlphaMode::Blend,
                perceptual_roughness: 0.08,
                cull_mode: None,
                double_sided: true,
                ..default()
            }),
            lamp: materials.add(StandardMaterial::from(Color::srgb(1.0, 0.8, 0.55))),
            sign: materials.add(StandardMaterial {
                // The letters glow; the board they're on stays dark.
                base_color: Color::linear_rgb(0.35, 0.35, 0.35),
                base_color_texture: Some(picture.clone()),
                emissive_texture: Some(picture),
                perceptual_roughness: 0.6,
                ..default()
            }),
        }
    }
}

fn lamps(house: &mut ChildSpawnerCommands) {
    for (at, bright, range) in [
        (Vec3::new(-1.0, 2.0, -2.4), INSIDE, 11.0),
        (Vec3::new(1.0, 2.8, 2.6), OUTSIDE, 13.0),
    ] {
        house.spawn((
            Shines(bright),
            PointLight {
                color: Color::linear_rgb(1.0, 0.62, 0.30),
                intensity: 0.0,
                range,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_translation(at),
        ));
    }
}

fn build(
    mut commands: Commands,
    skin: Res<Skin>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let stuff = Stuff::new(&mut images, &mut materials);
    let cup_mesh = meshes.add(house::cup());
    let cup = commands
        .spawn((
            Mesh3d(cup_mesh.clone()),
            MeshMaterial3d(stuff.plain.clone()),
            Visibility::Hidden,
        ))
        .id();
    let whole = commands
        .spawn((Transform::default(), Visibility::Hidden))
        .with_children(|house_| {
            for mesh in [house::stands(), house::pole()] {
                house_.spawn((
                    Mesh3d(meshes.add(mesh)),
                    MeshMaterial3d(stuff.plain.clone()),
                ));
            }
            for (mesh, material) in [
                (house::glows(), &stuff.lamp),
                (sign::faces(), &stuff.sign),
                (house::glass(), &stuff.glass),
            ] {
                house_.spawn((
                    Mesh3d(meshes.add(mesh)),
                    MeshMaterial3d(material.clone()),
                    NotShadowCaster,
                    // Also when it's behind you: all is ready before you first see it.
                    NoFrustumCulling,
                ));
            }
            lamps(house_);
            house_.spawn((
                Mesh3d(cup_mesh),
                MeshMaterial3d(stuff.plain.clone()),
                Transform::from_translation(guest::cup()),
            ));
        })
        .add_child(cup)
        .id();
    let body = meshes.add(person::mesh(&keeper::CLOTHES));
    let keeper = skin.person(&mut commands, body);
    let guests: Vec<_> = (GUESTS.iter())
        .map(|guest| meshes.add(person::mesh(&guest.clothes)))
        .collect();
    let guest = skin.person(&mut commands, guests[0].clone());
    commands
        .entity(whole)
        .add_children(&[keeper.whole, guest.whole]);
    commands.insert_resource(House {
        whole,
        keeper,
        guest,
        guests,
        cup,
        lit: [stuff.lamp, stuff.sign],
    });
}

/// Puts it into the mile you come to, if it has one.
fn open(
    mut commands: Commands,
    (drive, road, house): (Res<Drive>, Res<TheRoad>, Res<House>),
    mut cafe: ResMut<Cafe>,
    mut places: Query<(&mut Transform, &mut Visibility)>,
) {
    let mile = road.0.index_at(drive.s);
    if cafe.mile == Some(mile) {
        return;
    }
    cafe.mile = Some(mile);
    let Ok((mut at, mut seen)) = places.get_mut(house.whole) else {
        return;
    };
    let Some(there) = place(&road.0, mile) else {
        *seen = Visibility::Hidden;
        cafe.seats.clear();
        return;
    };
    (*at, *seen) = (there, Visibility::Visible);
    cafe.table.next();
    let body = house.guests[cafe.table.who].clone();
    commands.entity(house.guest.skin).insert(Mesh3d(body));
    let stools = STOOLS.map(|at| Vec3::new(at.x, STOOL, at.y));
    // Opposite the guest, and both at the other table.
    let benches = [(0, -1.0), (1, -1.0), (1, 1.0)].map(|(table, side)| {
        Vec3::new(TABLES[table].x + 0.82 * side, BENCH, TABLES[table].y - 0.2)
    });
    cafe.seats = (stools.into_iter().chain(benches))
        .map(|seat| there.transform_point(seat))
        .collect();
}

/// The cup before a stool, in the café's own coordinates.
fn before(stool: usize) -> Vec3 {
    Vec3::new(STOOLS[stool].x + 0.12, BAR, road::cafe::COUNTER.0 - 0.12)
}

/// How near its music is to somebody there, in its own coordinates: see `sound::Around::cafe`.
fn heard(p: Vec3) -> f32 {
    /// Metres from the wall to where it's gone.
    const FAR: f32 = 24.0;
    let out = Vec2::new(p.x.abs() - HALF, (p.z + DEEP / 2.0).abs() - DEEP / 2.0);
    let far = out.max(Vec2::ZERO).length();
    // It opens up as you come through the door.
    let inside = (-out.max_element() / 0.8).clamp(0.0, 1.0);
    0.5 * (1.0 - far / FAR).max(0.0) + 0.5 * inside
}

/// Whoever runs it sees you, and the cup comes to where you sit.
fn serve(
    (house, walk, others): (Res<House>, Res<Walk>, Res<Others>),
    (drive, time): (Res<Drive>, Res<Time<Virtual>>),
    (mut cafe, mut talk, mut around): (ResMut<Cafe>, ResMut<Talk>, ResMut<Around>),
    mut places: Query<(&mut Transform, &mut Visibility)>,
    mut people: Query<&mut Held>,
    shot: Option<Res<Shot>>,
) {
    around.now.cafe = 0.0;
    if cafe.seats.is_empty() {
        return;
    }
    let Ok((&there, _)) = places.get(house.whole) else {
        return;
    };
    let home = |p: Vec3| there.compute_affine().inverse().transform_point3(p);
    let you = others.0.afoot;
    let sits = walk.sits_at();
    let seat = sits.and_then(|at| cafe.seats.iter().position(|seat| seat.distance(at) < 0.1));
    let stool = seat.filter(|seat| *seat < STOOLS.len());
    let dt = time.delta_secs().min(0.05);
    around.now.cafe = heard(home(you.unwrap_or(drive.car.pos)));
    if let Some((words, ting)) = cafe.keeper.live(you.map(home), stool, dt) {
        talk.say(words.into());
        around.now.ting = ting;
    } else if let Some(words) = cafe.table.live(you.map(home), dt) {
        talk.say(words);
    }
    // For a picture it has been poured already.
    if shot.is_some() && stool.is_some() && cafe.keeper.cup.is_none() {
        for _ in 0..240 {
            cafe.keeper.live(you.map(home), stool, 0.02);
        }
    }
    let eyes = you.unwrap_or(drive.car.pos) + Vec3::Y * if seat.is_some() { 1.3 } else { 1.6 };
    // They face the room: turned round from -Z.
    let turned = Quat::from_rotation_y(std::f32::consts::PI);
    let own = there * Transform::from_translation(keeper::STANDS).with_rotation(turned);
    let look = (eyes.distance(own.translation) < 13.0)
        .then(|| looks(own.rotation, own.translation + Vec3::Y * 1.6, eyes));
    let at_table = there * guest::place();
    let sees = (eyes.distance(at_table.translation) < 4.5).then(|| {
        looks(
            at_table.rotation,
            at_table.translation + Vec3::Y * 1.1,
            eyes,
        )
    });
    if let Ok(mut held) = people.get_mut(house.guest.whole) {
        let wanted = cafe.table.pose(sees);
        held.0 = held.0.towards(&wanted, 1.0 - (-dt * 5.0).exp());
    }
    let cup_at = stool.or(cafe.keeper.cup).map_or(Vec3::Y, before);
    let from_them = turned.inverse() * (cup_at - keeper::STANDS + Vec3::Y * 0.08);
    if let Ok(mut held) = people.get_mut(house.keeper.whole) {
        let wanted = cafe.keeper.pose(look, from_them);
        held.0 = held.0.towards(&wanted, 1.0 - (-dt * 9.0).exp());
    }
    for (who, stands) in [
        (
            &house.keeper,
            Transform::from_translation(keeper::STANDS).with_rotation(turned),
        ),
        (&house.guest, guest::place()),
    ] {
        if let Ok((mut at, _)) = places.get_mut(who.whole) {
            at.set_if_neq(stands);
        }
    }
    if let Ok((mut at, mut seen)) = places.get_mut(house.cup) {
        at.translation = cup_at;
        seen.set_if_neq(if cafe.keeper.cup.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

/// Brighter when it's dark, so that by day it doesn't look like a lantern.
fn light(
    (house, weather): (Res<House>, Res<Weather>),
    mut lights: Query<(&mut PointLight, &Shines)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut lit: Local<Option<f32>>,
) {
    let dark = weather.night.max(0.6 * weather.cloud);
    if lit.is_some_and(|lit| (lit - dark).abs() < 0.01) {
        return;
    }
    *lit = Some(dark);
    for (mut light, shines) in &mut lights {
        light.intensity = shines.0 * (0.15 + 0.85 * dark);
    }
    let glow = LinearRgba::rgb(1.0, 0.72, 0.42);
    for (handle, emissive) in house.lit.iter().zip([
        glow * (3.0 + 5.0 * dark),
        LinearRgba::gray(0.5 + 2.5 * dark),
    ]) {
        if let Some(mut material) = materials.get_mut(handle) {
            material.emissive = emissive;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_music_gets_nearer_all_the_way_in() {
        // From the road to the door, and to the counter.
        let way = [40.0, 24.5, 12.0, 3.0, 0.1, -0.4, -0.8, -3.0];
        let near = way.map(|z| heard(Vec3::new(3.0, 0.0, z)));
        println!("{near:.2?}");
        assert!(near.is_sorted() && near[0] == 0.0 && near[7] == 1.0);
        assert!((0.45..0.51).contains(&near[4]));
    }
}
