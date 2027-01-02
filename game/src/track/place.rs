//! What stands beside the race track, from which metre to which: one list, and the meshes made of it.

use super::{
    across, around, balloon, behind,
    light::Cuts,
    models::{Model, Models},
    pieces, pits,
    shape::Shape,
    signs, stand,
    surface::{Built, Surfaces},
};
use crate::{
    look::{Lit, NOT_MIRRORED},
    world::{ComesAgain, TheTrack},
};
use bevy::{camera::visibility::RenderLayers, light::NotShadowCaster, prelude::*};
use road::Road;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum What {
    Rail,
    Fence,
    /// The wire of the fence, which one looks through.
    Net,
    /// So many rows of seats.
    Stand(u32),
    Garages,
    /// Its other side, and the yard before that.
    Back,
    Yard,
    YardEnd,
    PitWall,
    /// The ground from there to the garages.
    PitLane,
    /// These stand alone. The first two reach so many metres across the track.
    Gantry(f32),
    Flags(f32),
    Tower,
    /// Lamps on a long arm over the track, and coloured cloths on the rail.
    Arm,
    Banners,
    /// A low concrete wall, some of it red.
    Wall,
    /// Old tyres in front of the rail, red and white by turns.
    Tyres,
    Hoarding,
    /// Steps with rows of seats, under the open sky.
    Terrace,
    /// A hot-air balloon, its basket so many metres up.
    Balloon(f32),
    /// What people brought with them.
    Brought(Model),
}

/// Something from `from` to `to`, metres along, its front so far to the right of the middle.
#[derive(Clone, Copy, Debug)]
pub struct Row {
    pub what: What,
    pub from: f32,
    pub to: f32,
    pub lateral: f32,
    /// And at its far end.
    pub end: f32,
}

const fn row(what: What, from: f32, to: f32, lateral: f32) -> Row {
    Row {
        what,
        from,
        to,
        lateral,
        end: lateral,
    }
}

const fn one(what: What, at: f32, lateral: f32) -> Row {
    row(what, at, at, lateral)
}

/// The start and finish straight. The start line is at 0.
pub const STRAIGHT: &[Row] = &[
    row(What::Rail, -440.0, 340.0, -12.0),
    row(What::Fence, -440.0, 340.0, -12.5),
    row(What::Net, -440.0, 340.0, -12.5),
    row(What::Stand(behind::ROWS), -328.0, 336.0, behind::FRONT),
    row(What::PitLane, -320.0, 264.0, 10.0),
    row(What::PitWall, -320.0, 264.0, 10.0),
    row(What::Garages, -320.0, 144.0, 23.0),
    row(What::Rail, 264.0, 344.0, 13.0),
    row(What::Fence, 264.0, 344.0, 13.5),
    row(What::Net, 264.0, 344.0, 13.5),
    one(What::Gantry(21.0), 3.0, 10.6),
    one(What::Flags(21.0), 26.0, 10.6),
    one(What::Flags(21.0), 74.0, 10.6),
    one(What::Arm, 205.0, 10.6),
    row(What::Banners, 30.0, 62.0, -11.8),
    one(What::Tower, 148.0, 16.5),
];

/// Metres of track whose things are joined into one mesh: long enough for few draws, short enough
/// that what's behind you isn't drawn.
pub const STRETCH: f32 = 120.0;
/// From before the start line to a lap's end, 5,144 metres.
const STRETCHES: std::ops::Range<i32> = -4..41;

/// Puts up everything beside the lap, before the first picture.
pub fn put_up(
    mut commands: Commands,
    track: Res<TheTrack>,
    mut meshes: ResMut<Assets<Mesh>>,
    surfaces: Res<Surfaces>,
) {
    let list: Vec<Row> = STRAIGHT
        .iter()
        .copied()
        .chain(around::rows(&track.road))
        .chain(behind::rows())
        .collect();
    let models = Models::load();
    let mut cuts = Cuts::default();
    for stretch in STRETCHES {
        for (open, surface) in [(false, &surfaces.solid), (true, &surfaces.open)] {
            let list = list.iter().filter(|row| (row.what == What::Net) == open);
            let Some((origin, shape)) = build(list, &models, &track.road, stretch, &mut cuts)
            else {
                continue;
            };
            spawn(
                &mut commands,
                &mut meshes,
                surface,
                (track.lies, origin, shape),
                open,
            );
        }
    }
    let (origin, shape) = across::stand(&track.road);
    let far = (track.lies, origin, shape);
    spawn(&mut commands, &mut meshes, &surfaces.solid, far, false);
}

/// What's large and what's small, each by itself.
fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    surface: &Handle<Lit<Built>>,
    (lies, origin, shape): (Transform, Vec3, Shape),
    open: bool,
) {
    for (small, shape) in [false, true].into_iter().zip(shape.apart()) {
        if shape.triangles() == 0 {
            continue;
        }
        let mut stood = commands.spawn((
            Mesh3d(meshes.add(shape.mesh())),
            MeshMaterial3d(surface.clone()),
            lies * Transform::from_translation(origin),
            ComesAgain,
        ));
        if open || small {
            stood.insert(NotShadowCaster);
        }
        if small {
            stood.insert(RenderLayers::layer(NOT_MIRRORED));
        }
    }
}

impl Row {
    fn step(&self) -> f32 {
        match self.what {
            What::Rail | What::Fence | What::Net | What::Wall | What::Tyres | What::Terrace => {
                pieces::LENGTH
            }
            _ => pieces::BAY,
        }
    }

    fn piece(&self, number: u32, models: &Models) -> Shape {
        match self.what {
            What::Rail => pieces::rail(number),
            What::Fence => pieces::fence(),
            What::Net => pieces::net(),
            What::Stand(rows) => stand::stand(rows, [3.2, 3.2, 3.2], number),
            What::Garages => pits::garage(number),
            What::Back => behind::back(number),
            What::Yard => behind::yard(number),
            What::YardEnd => behind::yard_end(),
            What::PitWall => pits::pit_wall(number),
            What::PitLane => pits::pit_lane(),
            What::Gantry(across) => pieces::gantry(across),
            What::Flags(across) => pieces::flags(across),
            What::Tower => pieces::tower(),
            What::Arm => signs::arm(),
            What::Banners => signs::banners(number),
            What::Wall => around::wall(number),
            What::Tyres => around::tyres(number),
            What::Terrace => around::terrace(number),
            What::Hoarding => around::hoarding(number),
            What::Balloon(up) => balloon::balloon(up, number),
            What::Brought(model) => models.get(model).clone(),
        }
    }

    /// Where its pieces begin that belong to the stretch between `low` and `high`.
    fn within(&self, low: f32, high: f32) -> impl Iterator<Item = (u32, f32)> {
        let many = (((self.to - self.from) / self.step()).round() as u32).max(1);
        let all = (0..many).map(|i| (i, self.from + i as f32 * self.step()));
        all.filter(move |&(_, s)| s >= low && s < high)
            // Alone in its row, it goes by where it stands.
            .map(move |(i, s)| {
                (
                    if many == 1 {
                        (s / self.step()) as u32
                    } else {
                        i
                    },
                    s,
                )
            })
    }
}

/// Everything of `list` that begins in this stretch, and the place it's counted from.
pub fn build<'a>(
    list: impl IntoIterator<Item = &'a Row>,
    models: &Models,
    road: &Road,
    stretch: i32,
    cuts: &mut Cuts,
) -> Option<(Vec3, Shape)> {
    let (low, high) = (stretch as f32 * STRETCH, (stretch + 1) as f32 * STRETCH);
    let origin = road.at((low + high) * 0.5).pos;
    let mut all = Shape::default();
    let near = |row: &&Row| row.from < high && row.to >= low;
    let rows: Vec<&Row> = list.into_iter().filter(near).collect();
    for row in &rows {
        for (number, s) in row.within(low, high) {
            let long = (row.to - row.from).max(1.0);
            let lateral =
                |z: f32| row.lateral + (row.end - row.lateral) * (s + z - row.from) / long;
            let piece = row.piece(number, models);
            all.put(&piece, road, s, lateral, origin);
            let beside = rows.iter().filter(|other| {
                other.lateral * row.lateral > 0.0 && other.from <= s && other.to > s
            });
            let cut = cuts.of(beside.map(|other| {
                (
                    other.what,
                    (other.lateral - row.lateral) * row.lateral.signum(),
                )
            }));
            let places = piece.places.iter().zip(&piece.normals);
            all.opens.extend(places.map(|(at, normal)| match row.what {
                // Hardly any light gets under a lorry.
                What::Brought(_) => (0.25 + at.y * 0.7).min(1.0),
                _ => cut.open(at.truncate(), *normal),
            }));
        }
    }
    (all.triangles() > 0).then_some((origin, all))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No piece is lost or doubled between two stretches, and nothing stands on the track. The pit
    /// lane's ground may reach under its edge.
    #[test]
    fn every_piece_once_and_none_in_the_way() {
        let road = Road::track();
        let list: Vec<Row> = STRAIGHT
            .iter()
            .copied()
            .chain(around::rows(&road))
            .chain(behind::rows())
            .collect();
        let models = &Models::load();
        let mut cuts = Cuts::default();
        let (mut found, mut small) = (0, 0);
        for stretch in STRETCHES {
            let Some((origin, shape)) = build(&list, models, &road, stretch, &mut cuts) else {
                continue;
            };
            found += shape.triangles();
            let parts = shape.apart().map(|part| part.triangles());
            small += parts[1];
            assert_eq!(parts[0] + parts[1], shape.triangles());
            for p in shape.places.iter().map(|p| *p + origin) {
                let (s, lateral) = road.nearest(p.x, p.z);
                let frame = road.at(s);
                let over = !(0.1..4.0).contains(&(p.y - road.height(p.x, p.z)));
                assert!(
                    over || lateral.abs() > frame.half_width,
                    "{p} is in the way at {s}, {lateral} to the side"
                );
            }
        }
        let each = |row: &Row| {
            let pieces = row.within(f32::MIN, f32::MAX);
            pieces
                .map(|(number, _)| row.piece(number, models).triangles())
                .sum::<usize>()
        };
        assert_eq!(found, list.iter().map(each).sum::<usize>());
        println!("{found} triangles, {small} of them small");
    }
}
