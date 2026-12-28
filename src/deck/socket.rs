//! The socket a card plugs into, and the wire that comes with it.
//!
//! It is drawn where it touches the card. The page pulls it away and lets it slide back.

use serde::Serialize;

use super::{
    camera::{DOWN, level, seen},
    card::{TAB_LEFT, TAB_RIGHT},
    path::{Point, line, shape},
};

/// Wider than the tab by the same amount on both sides.
const LEFT: f64 = TAB_LEFT - 10.0;
const RIGHT: f64 = TAB_RIGHT + 10.0;
const MIDDLE: f64 = f64::midpoint(LEFT, RIGHT);

/// The side that takes the tab, and the side the wire leaves from.
const NEAR: f64 = 181.0;
const FAR: f64 = 199.0;

/// A little higher and lower than the card.
const TOP: f64 = 5.0;
const BOTTOM: f64 = -23.0;

/// How far a phone shows the socket pulled out. A wire from above is longer by the same distance,
/// so that its upper end still meets the text.
const PULLED: f64 = 66.0;

#[derive(Debug, Serialize)]
pub struct Socket {
    side: String,
    top: String,
    lead_side: Lead,
    lead_top: Lead,
    lead_top_long: Lead,
}

/// A wire and the contact where it leaves the socket.
#[derive(Debug, Serialize)]
struct Lead {
    wire: String,
    node: String,
}

impl Socket {
    pub fn draw() -> Self {
        Self {
            side: shape([
                seen((LEFT, NEAR), TOP),
                seen((RIGHT, NEAR), TOP),
                seen((RIGHT, NEAR), BOTTOM),
                seen((RIGHT, FAR), BOTTOM),
                seen((LEFT, FAR), BOTTOM),
                seen((LEFT, FAR), TOP),
            ]),
            top: level(
                &[(LEFT, NEAR), (RIGHT, NEAR), (RIGHT, FAR), (LEFT, FAR)],
                TOP,
            ),
            lead_side: Lead::from_the_side(),
            lead_top: Lead::from_above(-76.0),
            lead_top_long: Lead::from_above(-138.0),
        }
    }
}

impl Lead {
    /// Leaves the middle of the far side and runs on in the direction of the card.
    fn from_the_side() -> Self {
        let height = f64::midpoint(TOP, BOTTOM);
        let around = |u: f64, z: f64| seen((MIDDLE + u, FAR), height + z);
        Self {
            wire: line([
                seen((MIDDLE, FAR), height),
                seen((MIDDLE, FAR + 40.0), height),
            ]),
            node: shape([
                around(-7.0, 7.0),
                around(7.0, 7.0),
                around(7.0, -7.0),
                around(-7.0, -7.0),
            ]),
        }
    }

    /// Goes straight up from the left end of the top. `text` is where the text above it ends when
    /// the socket is pulled out.
    fn from_above(text: f64) -> Self {
        let centre: Point = (LEFT + 10.0, f64::midpoint(NEAR, FAR));
        let (x, y) = seen(centre, TOP);
        let around = |u: f64, v: f64| (centre.0 + u, centre.1 + v);
        Self {
            wire: line([(x, y), (x, text - DOWN * PULLED)]),
            node: level(
                &[
                    around(-6.0, -6.0),
                    around(6.0, -6.0),
                    around(6.0, 6.0),
                    around(-6.0, 6.0),
                ],
                TOP,
            ),
        }
    }
}
