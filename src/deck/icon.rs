//! Small icons for buttons, on a grid of 96 units.

use serde::Serialize;

/// `line` is stroked, `solid` is filled. Either can be empty.
#[derive(Debug, Serialize)]
struct Icon {
    line: &'static str,
    solid: &'static str,
}

#[derive(Debug, Serialize)]
pub struct Icons {
    list: Icon,
    grid: Icon,
    theme: Icon,
    dots: Icon,
    back: Icon,
    next: Icon,
    plus: Icon,
}

pub const ICONS: Icons = Icons {
    list: Icon {
        line: "M8 22H88M8 48H88M8 74H88",
        solid: "",
    },
    grid: Icon {
        line: "M12 12H42V42H12ZM54 12H84V42H54ZM12 54H42V84H12ZM54 54H84V84H54Z",
        solid: "",
    },
    theme: Icon {
        line: "M12 48A36 36 0 1 0 84 48A36 36 0 1 0 12 48ZM48 12V84",
        solid: "M48 12A36 36 0 0 1 48 84Z",
    },
    dots: Icon {
        line: "",
        solid: "M26 14H38V26H26ZM26 42H38V54H26ZM26 70H38V82H26Z\
                M58 14H70V26H58ZM58 42H70V54H58ZM58 70H70V82H58Z",
    },
    back: Icon {
        line: "M60 16L28 48L60 80",
        solid: "",
    },
    next: Icon {
        line: "M36 16L68 48L36 80",
        solid: "",
    },
    plus: Icon {
        line: "M48 14V82M14 48H82",
        solid: "",
    },
};

/// The large plus on the empty card where a new link goes.
#[derive(Debug, Serialize)]
pub struct Plus {
    shape: &'static str,
    placement: &'static str,
}

pub const PLUS: Plus = Plus {
    shape: "M40 10H56V40H86V56H56V86H40V56H10V40H40Z",
    placement: "translate(-32 -28) scale(.66)",
};
