//! The symbols, each with the tracks etched around it. The logos of sites are in `logos.rs`.

use serde::{Serialize, Serializer};

use super::{
    card::bus,
    etching::{self, Etching},
    logos::LOGOS,
    path::{Point, number},
};

/// Shapes are drawn on a grid of 96 units, enlarged and placed a little off the board's middle.
const GRID_HALF: f64 = 48.0;
const SCALE: f64 = 2.05;
pub const CENTRE: Point = (8.0, 4.0);

/// Drawn on the login page only, so no link can have it.
const LOGIN: &str = "key";

#[derive(Debug, Serialize)]
pub struct Symbol {
    label: &'static str,
    shape: &'static str,
    etching: String,
    vias: String,
    bus: String,
    /// How far from the board's right edge the bus ends. The bars of the grid view end there too.
    reach: i32,
}

/// Every symbol by its name, in the order the console offers them.
#[derive(Debug)]
pub struct Symbols(Vec<(&'static str, Symbol)>);

impl Symbols {
    pub(super) fn draw() -> Self {
        let designs = DESIGNS.into_iter().chain(LOGOS);
        Self(designs.map(|design| (design.name, design.draw())).collect())
    }

    pub fn get(&self, name: &str) -> &Symbol {
        let (_, symbol) = self.find(name);
        symbol
    }

    /// The name that a page can look up in the drawing.
    pub fn known_name(&self, name: &str) -> &'static str {
        let (known, _) = self.find(name);
        known
    }

    /// A name this version does not know gets the first symbol, so an old or a newer database still
    /// shows every link.
    fn find(&self, name: &str) -> &(&'static str, Symbol) {
        let mut all = self.0.iter();
        all.find(|(known, _)| *known == name).unwrap_or(&self.0[0])
    }
}

impl Serialize for Symbols {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_map(self.0.iter().map(|(name, symbol)| (name, symbol)))
    }
}

pub fn is_for_links(name: &str) -> bool {
    let mut designs = DESIGNS.iter().chain(&LOGOS);
    name != LOGIN && designs.any(|design| design.name == name)
}

/// Where a point of the grid lies on the board.
pub(super) fn on_board((x, y): Point) -> Point {
    (
        CENTRE.0 + (x - GRID_HALF) * SCALE,
        CENTRE.1 + (y - GRID_HALF) * SCALE,
    )
}

/// Puts a shape from the grid on the board.
pub(super) fn placement() -> String {
    let (left, top) = on_board((0.0, 0.0));
    format!("translate({} {}) scale({SCALE})", number(left), number(top))
}

pub(super) struct Design {
    pub name: &'static str,
    pub label: &'static str,
    /// Filled by the even-odd rule.
    pub shape: &'static str,
    pub etching: fn() -> Etching,
    /// Where the bus meets the left side of the shape.
    pub bus_end: i32,
}

impl Design {
    fn draw(self) -> Symbol {
        let Etching { lines, vias } = (self.etching)();
        Symbol {
            label: self.label,
            shape: self.shape,
            etching: lines,
            vias,
            bus: bus(Some(f64::from(self.bus_end))),
            reach: 180 - self.bus_end,
        }
    }
}

const DESIGNS: [Design; 13] = [
    Design {
        name: "camera",
        label: "Camera",
        shape: "M6 6H90V90H6ZM16 16V80H80V16ZM68 20H76V28H68Z\
                M57.3 49.5L64.7 62.2A23 23 0 0 1 45.8 69.5Z\
                M51.4 56.8L44.0 69.6A23 23 0 0 1 28.3 56.8Z\
                M42.1 55.3L27.3 55.3A23 23 0 0 1 30.5 35.3Z\
                M38.7 46.5L31.3 33.8A23 23 0 0 1 50.2 26.5Z\
                M44.6 39.2L52.0 26.4A23 23 0 0 1 67.7 39.2Z\
                M53.9 40.7L68.7 40.7A23 23 0 0 1 65.5 60.7Z",
        etching: etching::lens,
        bus_end: -70,
    },
    Design {
        name: "robot",
        label: "Robot",
        shape: "M23 38H73L89 52V67L73 83H23L7 67V52Z\
                M27.5 58.5A6.5 6.5 0 1 0 40.5 58.5A6.5 6.5 0 1 0 27.5 58.5Z\
                M55.5 58.5A6.5 6.5 0 1 0 68.5 58.5A6.5 6.5 0 1 0 55.5 58.5ZM35 71H61L56 76H40Z\
                M45 34L49 13L64 16L63 21L53 19L50.5 34Z\
                M64.5 18A6.5 6.5 0 1 0 77.5 18A6.5 6.5 0 1 0 64.5 18Z\
                M3.5 41A5.5 5.5 0 1 0 14.5 41A5.5 5.5 0 1 0 3.5 41Z\
                M81.5 41A5.5 5.5 0 1 0 92.5 41A5.5 5.5 0 1 0 81.5 41Z",
        etching: etching::thread,
        bus_end: -70,
    },
    Design {
        name: "book",
        label: "Book",
        shape: "M12 4H84V92H12ZM21 13V83H28V13ZM37 13V83H75V13ZM55 13H68V44L61.5 37.5L55 44Z",
        etching: etching::shelf,
        bus_end: -60,
    },
    Design {
        name: "code",
        label: "Code",
        shape: "M6 12H90V84H6ZM18 30L33 47L18 64H29L44 47L29 30ZM48 56V64H74V56Z",
        etching: etching::punched,
        bus_end: -70,
    },
    Design {
        name: "play",
        label: "Video",
        shape: "M30 6H66L90 30V66L66 90H30L6 66V30ZM37 28V68L71 48Z",
        etching: etching::lens,
        bus_end: -70,
    },
    Design {
        name: "music",
        label: "Music",
        shape: "M32 8H88V66L76 78H62L52 68V60L62 50H76V24H44V76L32 88H18L8 78V70L18 60H32Z",
        etching: etching::shelf,
        bus_end: -22,
    },
    Design {
        name: "film",
        label: "Film",
        shape: "M6 38H90V88H6ZM6 10H20L8 30H6ZM30 10H46L34 30H18ZM56 10H72L60 30H44Z\
                M82 10H90V22L85.2 30H70Z",
        etching: etching::shelf,
        bus_end: -70,
    },
    Design {
        name: "game",
        label: "Games",
        shape: "M20 24H76L92 40V66L80 78H72L60 64H36L24 78H16L4 66V40Z\
                M26 36V42H20V49H26V55H33V49H39V42H33V36ZM62 46V53H69V46ZM73 37V44H80V37Z",
        etching: etching::punched,
        bus_end: -70,
    },
    Design {
        name: "pen",
        label: "Writing",
        shape: "M66 6L90 30L80 40L56 16ZM50 22L74 46L38 82L8 88L14 58ZM18 66L16 80L30 77.5Z",
        etching: etching::shelf,
        bus_end: -50,
    },
    Design {
        name: "mail",
        label: "Mail",
        shape: "M6 14H90V20L48 56L6 20ZM6 31L48 67L90 31V82H6Z",
        etching: etching::thread,
        bus_end: -70,
    },
    Design {
        name: "chat",
        label: "Chat",
        shape: "M6 8H90V70H46L24 91V70H6ZM22 34V43H31V34ZM43.5 34V43H52.5V34ZM65 34V43H74V34Z",
        etching: etching::thread,
        bus_end: -70,
    },
    Design {
        name: "globe",
        label: "Website",
        shape: "M5 48A43 43 0 1 0 91 48A43 43 0 1 0 5 48ZM43 14V29H35.5C37 22.5 40 17 43 14Z\
                M53 14C56 17 59 22.5 60.5 29H53Z\
                M25.5 29H18.8C22 23.5 26.5 19.5 31 17C28.5 20.5 26.8 24.5 25.5 29Z\
                M65 17C69.5 19.5 74 23.5 77.2 29H70.5C69.2 24.5 67.5 20.5 65 17Z\
                M14.5 38H24C23.3 44.5 23.3 51.5 24 58H14.5C12.5 51.5 12.5 44.5 14.5 38Z\
                M34 38H43V58H34C33.2 51.5 33.2 44.5 34 38ZM53 38H62C62.8 44.5 62.8 51.5 62 58H53Z\
                M72 38H81.5C83.5 44.5 83.5 51.5 81.5 58H72C72.7 51.5 72.7 44.5 72 38Z\
                M18.8 67H25.5C26.8 71.5 28.5 75.5 31 79C26.5 76.5 22 72.5 18.8 67Z\
                M35.5 67H43V82C40 79 37 73.5 35.5 67ZM53 67H60.5C59 73.5 56 79 53 82Z\
                M70.5 67H77.2C74 72.5 69.5 76.5 65 79C67.5 75.5 69.2 71.5 70.5 67Z",
        etching: etching::lens,
        bus_end: -72,
    },
    Design {
        name: "key",
        label: "Key",
        shape: "M20 26H42L54 38V42H92V56H86V68H75V56H69V64H58V56H54V60L42 72H20L8 60V38Z\
                M22 42V56H36V42Z",
        etching: etching::punched,
        bus_end: -62,
    },
];

#[cfg(test)]
mod tests {
    use super::{Symbols, is_for_links};

    #[test]
    fn the_key_belongs_to_the_login_page() {
        assert!(is_for_links("camera"));
        assert!(!is_for_links("key"));
        assert!(!is_for_links("rocket"));
    }

    #[test]
    fn an_unknown_name_gets_the_first_symbol() {
        let symbols = Symbols::draw();
        assert_eq!(symbols.get("robot").label, "Robot");
        assert_eq!(symbols.get("rocket").label, "Camera");
        assert_eq!(symbols.known_name("robot"), "robot");
        assert_eq!(symbols.known_name("rocket"), "camera");
    }
}
