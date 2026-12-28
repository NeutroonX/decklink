//! SVG path data.

use std::fmt::{self, Display, Formatter};

pub type Point = (f64, f64);

/// Writes a number with one decimal, or none when the decimal is zero.
struct Number(f64);

impl Display for Number {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let text = format!("{:.1}", self.0);
        let short = text.strip_suffix(".0").unwrap_or(&text);
        f.write_str(if short == "-0" { "0" } else { short })
    }
}

pub fn number(value: f64) -> impl Display {
    Number(value)
}

/// An open line through the points.
pub fn line(points: impl IntoIterator<Item = Point>) -> String {
    let points: Vec<_> = points
        .into_iter()
        .map(|(x, y)| format!("{} {}", number(x), number(y)))
        .collect();
    format!("M{}", points.join("L"))
}

/// A closed shape with the points as its corners.
pub fn shape(corners: impl IntoIterator<Item = Point>) -> String {
    line(corners) + "Z"
}

pub fn rectangle((x, y): Point, width: f64, height: f64) -> String {
    let (left, right) = (number(x), number(x + width));
    let (top, bottom) = (number(y), number(y + height));
    format!("M{left} {top}H{right}V{bottom}H{left}Z")
}

pub fn circle((x, y): Point, radius: f64) -> String {
    let (left, right) = (number(x - radius), number(x + radius));
    let (y, r) = (number(y), number(radius));
    format!("M{left} {y}A{r} {r} 0 1 0 {right} {y}A{r} {r} 0 1 0 {left} {y}Z")
}
