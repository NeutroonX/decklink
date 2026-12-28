//! The machine under the closed deck, with the name of the product on its side.

use serde::Serialize;

use super::{
    camera::{ACROSS, DOWN, level, seen, wall},
    path::number,
};

/// From the middle to an edge, a little wider than a card.
const HALF: f64 = 190.0;
const THICKNESS: f64 = 40.0;

/// The size of the lettering on the machine, whose own height is 100 units.
const LETTERING: f64 = 0.27;

#[derive(Debug, Serialize)]
pub struct Base {
    face: String,
    side: String,
    /// The picture's left edge and width, one unit wider than the machine on each side.
    left: i32,
    width: i32,
    /// From the picture's upper edge to the middle of the machine's face.
    rise: i32,
    height: i32,
    /// How much higher each card of the closed deck lies than the one below it.
    step: i32,
    word_placement: String,
}

impl Base {
    pub fn draw() -> Self {
        let (x, y) = seen((-HALF, HALF), 0.0);
        let margin = (THICKNESS - 100.0 * LETTERING) / 2.0;
        Self {
            face: level(
                &[(-HALF, -HALF), (HALF, -HALF), (HALF, HALF), (-HALF, HALF)],
                0.0,
            ),
            side: wall((-HALF, HALF), (HALF, HALF), THICKNESS)
                + &wall((HALF, HALF), (HALF, -HALF), THICKNESS),
            left: -343,
            width: 686,
            rise: 134,
            height: 310,
            step: 26,
            word_placement: format!(
                "matrix({ACROSS} {DOWN} 0 1 {} {}) translate(26 {}) scale({LETTERING})",
                number(x),
                number(y),
                number(margin),
            ),
        }
    }
}

/// The product's name. Its strokes are drawn as lines.
#[derive(Debug, Serialize)]
pub struct Wordmark {
    view_box: &'static str,
    shape: &'static str,
}

pub const WORDMARK: Wordmark = Wordmark {
    view_box: "0 0 669 100",
    shape: "M10 38V10H50L70 30V70L50 90H10V56M169 10H121L105 26V74L121 90H169M123 50H159\
            M260 10H216L196 30V70L216 90H260M287 0V100M346 0V22L320 48V52L346 78V100M305 50H321\
            M382 0V74L398 90H442M469 0V22M469 36V100M504 100V10H542L563 31V100M599 0V100\
            M658 0V22L632 48V52L658 78V100M617 50H633",
};
