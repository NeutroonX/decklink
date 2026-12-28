//! The one camera angle.
//!
//! On a board, `u` runs along one edge to the lower right of the picture and `v` along the other
//! edge to the lower left. `z` is the height over the board's face. The middle of the face is the
//! origin of both the board and the picture.

use super::path::{Point, shape};

/// How far one step along an edge goes across the picture, and how far down.
pub const ACROSS: f64 = 0.9;
pub const DOWN: f64 = 0.35;

pub fn seen((u, v): Point, z: f64) -> Point {
    (ACROSS * (u - v), DOWN * (u + v) - z)
}

/// A shape that lies level, at height `z`.
pub fn level(corners: &[Point], z: f64) -> String {
    shape(corners.iter().map(|&corner| seen(corner, z)))
}

/// The side of a board under the edge between two corners.
pub fn wall(from: Point, to: Point, thickness: f64) -> String {
    shape([
        seen(from, 0.0),
        seen(to, 0.0),
        seen(to, -thickness),
        seen(from, -thickness),
    ])
}
