//! A card: a square board with a connector tab on its lower left edge.

use serde::Serialize;

use super::{
    camera::{ACROSS, DOWN, level, wall},
    path::{Point, line, rectangle},
    symbol,
};

/// From the middle of the board to an edge.
pub const HALF: f64 = 180.0;
const THICKNESS: f64 = 18.0;

/// The tab sticks out of the edge between `TAB_LEFT` and `TAB_RIGHT`, as far as `TAB_END`.
pub const TAB_LEFT: f64 = -160.0;
pub const TAB_RIGHT: f64 = -8.0;
pub const TAB_END: f64 = 198.0;

/// The contacts on the tab. They begin just inside the edge of the board.
const PINS: u8 = 8;
pub const PIN_TOP: f64 = 178.0;
const PIN_WIDTH: f64 = 10.0;
const PIN_STEP: f64 = 18.0;
const PIN_MARGIN: f64 = 8.0;

/// Three lines carry the signal from the first three pins to the symbol: up to a level of their
/// own, around a cut corner, then to the right.
pub const BUS_LEVELS: [i32; 3] = [16, 29, 42];
pub const BUS_CORNER: f64 = 12.0;

#[derive(Debug, Serialize)]
pub struct Card {
    view_box: &'static str,
    face: String,
    side: String,
    light: String,
    pins: String,
    projection: String,
    placement: String,
}

impl Card {
    pub fn draw() -> Self {
        Self {
            view_box: "-388 -130 716 300",
            face: level(
                &[
                    (-HALF, -HALF),
                    (HALF, -HALF),
                    (HALF, HALF),
                    (TAB_RIGHT, HALF),
                    (TAB_RIGHT, TAB_END),
                    (TAB_LEFT, TAB_END),
                    (TAB_LEFT, HALF),
                    (-HALF, HALF),
                ],
                0.0,
            ),
            side: [
                ((-HALF, HALF), (TAB_LEFT, HALF)),
                ((TAB_LEFT, TAB_END), (TAB_RIGHT, TAB_END)),
                ((TAB_RIGHT, TAB_END), (TAB_RIGHT, HALF)),
                ((TAB_RIGHT, HALF), (HALF, HALF)),
                ((HALF, HALF), (HALF, -HALF)),
            ]
            .map(|(from, to)| wall(from, to, THICKNESS))
            .concat(),
            light: rectangle((134.0, -150.0), 15.0, 15.0),
            pins: (0..PINS)
                .map(|pin| rectangle((pin_left(pin), PIN_TOP), PIN_WIDTH, TAB_END - PIN_TOP))
                .collect(),
            projection: format!("matrix({ACROSS} {DOWN} -{ACROSS} {DOWN} 0 0)"),
            placement: symbol::placement(),
        }
    }
}

fn pin_left(pin: u8) -> f64 {
    TAB_LEFT + PIN_MARGIN + PIN_STEP * f64::from(pin)
}

/// The middle of the pin where each bus line starts, and the level it rises to.
pub fn bus_lines() -> impl Iterator<Item = (f64, i32)> {
    (0..)
        .zip(BUS_LEVELS)
        .map(|(pin, level)| (pin_left(pin) + PIN_WIDTH / 2.0, level))
}

/// The bus as far as its corners, or on to where the symbol begins.
pub fn bus(symbol_left: Option<f64>) -> String {
    bus_lines()
        .map(|(pin, level)| {
            let level = f64::from(level);
            let rise: [Point; 3] = [
                (pin, PIN_TOP),
                (pin, level + BUS_CORNER),
                (pin + BUS_CORNER, level),
            ];
            line(rise.into_iter().chain(symbol_left.map(|x| (x, level))))
        })
        .collect()
}
