//! The drawing. Every path on a card is computed here, once, from a few measures.
//!
//! A card is a square board with a connector on one edge. The list view shows it from one fixed
//! camera angle, the grid view from straight above. All numbers are units of the drawing; the page
//! decides how large a unit is.

mod base;
mod camera;
mod card;
mod etching;
mod flat;
mod icon;
mod logos;
pub mod matrix;
mod path;
mod socket;
pub mod symbol;

use std::sync::LazyLock;

use serde::Serialize;

use self::{
    base::{Base, WORDMARK, Wordmark},
    card::Card,
    flat::Flat,
    icon::{ICONS, Icons, PLUS, Plus},
    socket::Socket,
    symbol::Symbols,
};

/// The whole drawing, in the shape the templates and the console read.
#[derive(Debug, Serialize)]
pub struct Art {
    card: Card,
    socket: Socket,
    flat: Flat,
    base: Base,
    plus: Plus,
    pub symbols: Symbols,
    icons: Icons,
    wordmark: Wordmark,
}

pub fn art() -> &'static Art {
    static ART: LazyLock<Art> = LazyLock::new(|| Art {
        card: Card::draw(),
        socket: Socket::draw(),
        flat: Flat::draw(),
        base: Base::draw(),
        plus: PLUS,
        symbols: Symbols::draw(),
        icons: ICONS,
        wordmark: WORDMARK,
    });
    &ART
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::art;

    /// Notes every value that is not the approved one, with the way to it.
    fn compare(way: &str, approved: &Value, drawn: &Value, differences: &mut Vec<String>) {
        match (approved, drawn) {
            (Value::Object(approved), Value::Object(drawn)) if approved.keys().eq(drawn.keys()) => {
                for (key, value) in approved {
                    compare(&format!("{way}.{key}"), value, &drawn[key], differences);
                }
            }
            (Value::Array(approved), Value::Array(drawn)) if approved.len() == drawn.len() => {
                for (index, (approved, drawn)) in approved.iter().zip(drawn).enumerate() {
                    compare(&format!("{way}[{index}]"), approved, drawn, differences);
                }
            }
            _ if approved != drawn => {
                differences.push(format!("{way}\n  approved {approved}\n  drawn    {drawn}"));
            }
            _ => {}
        }
    }

    #[test]
    fn the_drawing_is_the_approved_one() {
        let approved = include_str!("../../tests/fixtures/art.json");
        let mut differences = Vec::new();
        compare(
            "art",
            &serde_json::from_str(approved).unwrap(),
            &serde_json::to_value(art()).unwrap(),
            &mut differences,
        );
        assert!(differences.is_empty(), "{}", differences.join("\n"));
    }

    /// The console offers the symbols in the order they are written.
    #[test]
    fn the_symbols_keep_their_order() {
        let drawn = serde_json::to_string(&art().symbols).unwrap();
        let places = [
            "camera",
            "robot",
            "book",
            "code",
            "play",
            "music",
            "film",
            "game",
            "pen",
            "mail",
            "chat",
            "globe",
            "key",
            "x",
            "threads",
            "bluesky",
            "mastodon",
            "facebook",
            "linkedin",
            "whatsapp",
            "telegram",
            "discord",
            "tiktok",
            "youtube",
            "twitch",
            "spotify",
            "letterboxd",
            "pinterest",
            "substack",
            "medium",
            "github",
        ]
        .map(|name| drawn.find(&format!(r#""{name}":{{"#)).expect(name));
        assert!(places.is_sorted(), "{places:?}");
    }
}
