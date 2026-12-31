//! The lines each letter is made of, in a box 1 tall with 0,0 at the top left. A letter that's missing
//! goes in the function its place in the alphabet says.

use super::Point;

// The line has thickness, so its middle stays inside the box.
const T: f32 = 0.075;
const B: f32 = 0.925;
const W: f32 = 0.5;
const R: f32 = 0.25;

/// A letter's width and its lines.
pub fn glyph(letter: char) -> (f32, Vec<Vec<Point>>) {
    let letter = letter.to_ascii_uppercase();
    let strokes = match letter {
        'A'..='M' => a_to_m(letter),
        'N'..='Z' => n_to_z(letter),
        '0'..='9' => digit(letter),
        _ => mark(letter),
    };
    if strokes.is_empty() {
        // A space, or one we can't write.
        return (0.25, strokes);
    }
    let width = strokes
        .iter()
        .flatten()
        .fold(0.0f32, |width, point| width.max(point.0));
    (width, strokes)
}

/// Part of an oval, in degrees; 0 is right and 90 is down.
fn arc(x: f32, y: f32, rx: f32, ry: f32, from: f32, to: f32) -> Vec<Point> {
    (0..=14)
        .map(|i| {
            let angle = (from + (to - from) * i as f32 / 14.0).to_radians();
            (x + rx * angle.cos(), y + ry * angle.sin())
        })
        .collect()
}

fn join(parts: &[Vec<Point>]) -> Vec<Point> {
    parts.concat()
}

fn l(points: &[Point]) -> Vec<Point> {
    points.to_vec()
}

/// An O this wide from its middle.
fn ring(r: f32) -> Vec<Point> {
    let mut round = join(&[
        arc(r, 0.34, r, 0.265, -180.0, 0.0),
        arc(r, 0.66, r, 0.265, 0.0, 180.0),
    ]);
    round.push(round[0]);
    round
}

/// A to M.
fn a_to_m(letter: char) -> Vec<Vec<Point>> {
    match letter {
        'A' => vec![
            l(&[(0.0, B), (0.27, T), (0.54, B)]),
            l(&[(0.1, 0.64), (0.44, 0.64)]),
        ],
        'B' => vec![
            join(&[
                l(&[(0.0, B), (0.0, T), (0.26, T)]),
                arc(0.26, 0.28, 0.2, 0.205, -90.0, 90.0),
                l(&[(0.0, 0.485)]),
            ]),
            join(&[
                l(&[(0.0, 0.485)]),
                arc(0.27, 0.705, 0.23, 0.22, -90.0, 90.0),
                l(&[(0.0, B)]),
            ]),
        ],
        'C' => vec![join(&[
            arc(R, 0.33, R, 0.255, -20.0, -180.0),
            arc(R, 0.67, R, 0.255, 180.0, 20.0),
        ])],
        'D' => vec![join(&[
            l(&[(0.0, B), (0.0, T)]),
            arc(0.22, 0.36, 0.28, 0.285, -90.0, 0.0),
            arc(0.22, 0.64, 0.28, 0.285, 0.0, 90.0),
            l(&[(0.0, B)]),
        ])],
        'E' => vec![
            l(&[(0.43, T), (0.0, T), (0.0, B), (0.43, B)]),
            l(&[(0.0, 0.49), (0.36, 0.49)]),
        ],
        'F' => vec![
            l(&[(0.43, T), (0.0, T), (0.0, B)]),
            l(&[(0.0, 0.5), (0.36, 0.5)]),
        ],
        'G' => vec![join(&[
            arc(R, 0.33, R, 0.255, -20.0, -180.0),
            arc(R, 0.67, R, 0.255, 180.0, 0.0),
            l(&[(W, 0.54), (0.3, 0.54)]),
        ])],
        'H' => vec![
            l(&[(0.0, T), (0.0, B)]),
            l(&[(W, T), (W, B)]),
            l(&[(0.0, 0.49), (W, 0.49)]),
        ],
        'I' => vec![l(&[(0.0, T), (0.0, B)])],
        'J' => vec![join(&[
            l(&[(0.42, T)]),
            arc(0.21, 0.7, 0.21, 0.225, 0.0, 165.0),
        ])],
        'K' => vec![
            l(&[(0.0, T), (0.0, B)]),
            l(&[(0.47, T), (0.0, 0.6)]),
            l(&[(0.17, 0.42), (W, B)]),
        ],
        'L' => vec![l(&[(0.0, T), (0.0, B), (0.42, B)])],
        'M' => vec![l(&[(0.0, B), (0.0, T), (0.31, 0.7), (0.62, T), (0.62, B)])],
        _ => vec![],
    }
}

/// N to Z.
fn n_to_z(letter: char) -> Vec<Vec<Point>> {
    match letter {
        'N' => vec![l(&[(0.0, B), (0.0, T), (W, B), (W, T)])],
        'O' => vec![ring(0.26)],
        'P' => vec![join(&[
            l(&[(0.0, B), (0.0, T), (0.25, T)]),
            arc(0.25, 0.31, 0.23, 0.235, -90.0, 90.0),
            l(&[(0.0, 0.545)]),
        ])],
        'Q' => {
            vec![ring(0.26), l(&[(0.3, 0.68), (0.54, 0.97)])]
        }
        'R' => {
            let mut all = n_to_z('P');
            all.push(l(&[(0.25, 0.545), (0.49, B)]));
            all
        }
        'S' => vec![join(&[
            arc(0.24, 0.285, 0.225, 0.21, -15.0, -180.0),
            arc(0.24, 0.285, 0.225, 0.21, 180.0, 110.0),
            arc(0.24, 0.7, 0.24, 0.225, -70.0, 0.0),
            arc(0.24, 0.7, 0.24, 0.225, 0.0, 165.0),
        ])],
        'T' => vec![l(&[(0.0, T), (W, T)]), l(&[(0.25, T), (0.25, B)])],
        'U' => vec![join(&[
            l(&[(0.0, T)]),
            arc(R, 0.675, R, 0.25, 180.0, 0.0),
            l(&[(W, T)]),
        ])],
        'V' => vec![l(&[(0.0, T), (0.26, B), (0.52, T)])],
        'W' => vec![l(&[(0.0, T), (0.18, B), (0.36, 0.2), (0.54, B), (0.72, T)])],
        'X' => vec![l(&[(0.0, T), (W, B)]), l(&[(W, T), (0.0, B)])],
        'Y' => vec![
            l(&[(0.0, T), (0.26, 0.52), (0.52, T)]),
            l(&[(0.26, 0.52), (0.26, B)]),
        ],
        'Z' => vec![l(&[(0.0, T), (0.47, T), (0.0, B), (0.48, B)])],
        _ => vec![],
    }
}

/// 0 to 9.
fn digit(letter: char) -> Vec<Vec<Point>> {
    match letter {
        '0' => vec![ring(0.23)],
        '1' => vec![l(&[(0.0, 0.24), (0.17, T), (0.17, B)])],
        '2' => vec![join(&[
            arc(0.23, 0.3, 0.225, 0.225, -170.0, 25.0),
            l(&[(0.0, B), (0.47, B)]),
        ])],
        '3' => vec![join(&[
            arc(0.22, 0.28, 0.2, 0.205, -160.0, 90.0),
            arc(0.22, 0.7, 0.24, 0.225, -90.0, 160.0),
        ])],
        '4' => vec![l(&[(0.38, B), (0.38, T), (0.0, 0.66), (0.52, 0.66)])],
        '5' => vec![join(&[
            l(&[(0.42, T), (0.05, T), (0.02, 0.45)]),
            arc(0.22, 0.65, 0.24, 0.275, -115.0, 150.0),
        ])],
        '6' => vec![l(&[(0.36, T), (0.05, 0.55)]), {
            let mut o = arc(0.235, 0.68, 0.235, 0.245, 0.0, 180.0);
            o.extend(arc(0.235, 0.68, 0.235, 0.245, 180.0, 360.0));
            o
        }],
        '7' => vec![l(&[(0.0, T), (0.45, T), (0.14, B)])],
        '8' => {
            let whole = |y, rx, ry| {
                join(&[
                    arc(0.23, y, rx, ry, 0.0, 180.0),
                    arc(0.23, y, rx, ry, 180.0, 360.0),
                ])
            };
            vec![whole(0.28, 0.2, 0.205), whole(0.7, 0.23, 0.225)]
        }
        '9' => vec![l(&[(0.11, B), (0.42, 0.45)]), {
            let mut o = arc(0.235, 0.32, 0.235, 0.245, 0.0, 180.0);
            o.extend(arc(0.235, 0.32, 0.235, 0.245, 180.0, 360.0));
            o
        }],
        _ => vec![],
    }
}

/// What isn't a letter.
fn mark(letter: char) -> Vec<Vec<Point>> {
    match letter {
        '-' => vec![l(&[(0.0, 0.53), (0.24, 0.53)])],
        ',' => vec![l(&[(0.05, 0.9), (0.0, 1.06)])],
        '.' => vec![l(&[(0.0, 0.91), (0.01, 0.91)])],
        '\'' => vec![l(&[(0.0, 0.08), (0.0, 0.24)])],
        '&' | '+' => vec![
            l(&[(0.0, 0.53), (0.36, 0.53)]),
            l(&[(0.18, 0.35), (0.18, 0.71)]),
        ],
        _ => vec![],
    }
}
