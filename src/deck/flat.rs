//! The same card seen from straight above, for the grid view.
//!
//! The page stretches the card to the size it needs. So the tab, the socket and the level part of
//! the bus are separate pieces.

use serde::Serialize;

use super::{
    card::{BUS_CORNER, HALF, PIN_TOP, TAB_END, TAB_LEFT, TAB_RIGHT, bus, bus_lines},
    path::rectangle,
};

#[derive(Debug, Serialize)]
pub struct Flat {
    view_box: &'static str,
    bus: String,
    tracks: Vec<Track>,
    tab: Tab,
    socket: Socket,
}

/// The level part of a bus line, measured from the card's upper left corner. The page draws it as
/// a bar that grows with the card.
#[derive(Debug, Serialize)]
struct Track {
    start: f64,
    level: i32,
}

#[derive(Debug, Serialize)]
struct Tab {
    view_box: &'static str,
    side: String,
    face: String,
    edge: String,
}

#[derive(Debug, Serialize)]
struct Socket {
    view_box: &'static str,
    side: String,
    top: String,
}

impl Flat {
    pub fn draw() -> Self {
        let width = TAB_RIGHT - TAB_LEFT;
        Self {
            view_box: "-180 -180 360 360",
            bus: bus(None),
            tracks: bus_lines().map(Track::after).collect(),
            tab: Tab {
                view_box: "-162 178 156 34",
                side: rectangle((TAB_LEFT - 1.0, TAB_END), width + 2.0, 12.0),
                face: rectangle((TAB_LEFT, PIN_TOP), width, TAB_END - PIN_TOP),
                edge: format!("M{TAB_LEFT} {HALF}V{TAB_END}H{TAB_RIGHT}V{HALF}"),
            },
            socket: Socket {
                view_box: "-172 220 176 38",
                side: rectangle((TAB_LEFT - 10.0, 222.0), width + 20.0, 34.0),
                top: rectangle((TAB_LEFT - 10.0, 222.0), width + 20.0, 9.0),
            },
        }
    }
}

impl Track {
    /// The bar starts a little before the corner of its line and one unit above the middle of it,
    /// so the two join without a gap.
    fn after((pin, level): (f64, i32)) -> Self {
        let start = pin + BUS_CORNER + HALF - 0.7;
        Self {
            start: (start * 10.0).round() / 10.0,
            level: level + 179,
        }
    }
}
