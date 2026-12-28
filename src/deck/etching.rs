//! The fine tracks etched around a symbol. Each of the four patterns fits a kind of symbol.

use super::{
    path::{Point, circle, line, number, rectangle},
    symbol,
};

/// `lines` is stroked. `vias` are the round contacts where a line ends, and are filled.
#[derive(Debug, Default)]
pub struct Etching {
    pub lines: String,
    pub vias: String,
}

const VIA: f64 = 4.5;

/// Light paths that leave the three free sides of a lens.
pub fn lens() -> Etching {
    let mut etching = Etching::default();
    for turns in [0, 1, 3] {
        for (start, corner, end) in [
            (-48.0, 146.0, 34.0),
            (-30.0, 130.0, 52.0),
            (-12.0, 114.0, 70.0),
        ] {
            let path: [Point; 4] = [
                (94.0, start),
                (corner - 10.0, start),
                (corner, start + 10.0),
                (corner, end),
            ];
            etching.lines += &line(path.map(|point| turned(point, turns)));
            etching.vias += &circle(turned((corner, end + 5.0), turns), VIA);
        }
    }
    etching
}

/// A point after some quarter turns around the symbol.
fn turned(point: Point, quarters: u8) -> Point {
    let (centre_x, centre_y) = symbol::CENTRE;
    let (mut x, mut y) = (point.0 - centre_x, point.1 - centre_y);
    for _ in 0..quarters {
        (x, y) = (-y, x);
    }
    (x + centre_x, y + centre_y)
}

/// A comment thread, and the waves of an antenna on air.
pub fn thread() -> Etching {
    let branches: [&[Point]; 4] = [
        &[(-96.0, -158.0), (-96.0, -52.0), (-78.0, -52.0)],
        &[(-96.0, -140.0), (-78.0, -140.0)],
        &[(-96.0, -108.0), (-78.0, -108.0)],
        &[(-73.0, -103.0), (-73.0, -80.0), (-55.0, -80.0)],
    ];
    let comments: [&[Point]; 4] = [
        &[(-69.0, -140.0), (12.0, -140.0)],
        &[(-69.0, -108.0), (-16.0, -108.0)],
        &[(-46.0, -80.0), (-14.0, -80.0)],
        &[(-69.0, -52.0), (-40.0, -52.0)],
    ];
    let speakers = [
        (-73.0, -140.0),
        (-73.0, -108.0),
        (-50.0, -80.0),
        (-73.0, -52.0),
    ];
    Etching {
        lines: branches
            .into_iter()
            .chain(comments)
            .map(|points| line(points.iter().copied()))
            .chain([28.0, 44.0, 60.0, 76.0].map(wave))
            .collect(),
        vias: speakers.map(|speaker| circle(speaker, VIA)).concat(),
    }
}

/// A quarter circle to the upper right of the robot's antenna.
fn wave(radius: f64) -> String {
    let (x, y) = symbol::on_board((71.0, 18.0));
    let [(from_x, from_y), (to_x, to_y)] = [-78.0_f64, 12.0].map(|degrees| {
        let (sin, cos) = degrees.to_radians().sin_cos();
        (x + radius * cos, y + radius * sin)
    });
    format!(
        "M{} {}A{radius} {radius} 0 0 1 {} {}",
        number(from_x),
        number(from_y),
        number(to_x),
        number(to_y),
    )
}

/// A shelf with the spines of books on it.
pub fn shelf() -> Etching {
    const BOARD: f64 = -106.0;
    const GAP: f64 = 4.0;
    /// Width and height of each spine.
    const SPINES: [(f64, f64); 15] = [
        (14.0, 40.0),
        (10.0, 50.0),
        (18.0, 34.0),
        (12.0, 46.0),
        (12.0, 46.0),
        (8.0, 28.0),
        (16.0, 52.0),
        (14.0, 38.0),
        (20.0, 30.0),
        (10.0, 48.0),
        (12.0, 42.0),
        (16.0, 36.0),
        (9.0, 52.0),
        (14.0, 32.0),
        (12.0, 44.0),
    ];

    let mut left = -146.0;
    let spines = SPINES.map(|(width, height)| {
        let (right, top) = (left + width, BOARD - height);
        let spine = format!("M{left} {BOARD}V{top}H{right}V{BOARD}");
        left = right + GAP;
        spine
    });
    Etching {
        lines: line([(-150.0, BOARD), (116.0, BOARD)]) + &spines.concat(),
        ..Etching::default()
    }
}

/// Rows of punched holes, like an old program on a card.
pub fn punched() -> Etching {
    const ROWS: [&str; 4] = [
        "......##...####",
        "####..#.####.##",
        "..#.#.#....####",
        "####.##.###.#.#",
    ];
    const HOLE: f64 = 8.0;

    let mut lines = String::new();
    for (y, row) in (0_i32..).zip(ROWS) {
        for (x, _) in (0_i32..).zip(row.chars()).filter(|&(_, mark)| mark == '#') {
            let corner = (f64::from(18 * x - 146), f64::from(16 * y - 160));
            lines += &rectangle(corner, HOLE, HOLE);
        }
    }
    Etching {
        lines,
        ..Etching::default()
    }
}
