use serde::Serialize;

use crate::{
    deck::{art, matrix::Lettering, symbol::Symbol},
    models::{hero, links, owners},
};

/// For `deck.html`.
#[derive(Serialize)]
pub struct DeckPage<'a> {
    pub owner: Owner<'a>,
    pub intro: Intro<'a>,
    pub hero: Vec<HeroCard<'a>>,
    pub slots: Vec<Slot<'a>>,
    pub opening: bool,
}

/// For `not_found.html`.
#[derive(Serialize)]
pub struct NotFoundPage<'a> {
    pub owner: Owner<'a>,
    pub stack: Vec<&'static Symbol>,
}

/// For `login.html`.
#[derive(Serialize)]
pub struct LoginPage<'a> {
    pub error: Option<&'a str>,
    pub stack: Vec<&'static Symbol>,
}

/// The words on the page.
#[derive(Serialize)]
pub struct Owner<'a> {
    handle: &'a str,
    tagline: &'a str,
    badge: Option<Lettering<'a>>,
    note: Note<'a>,
}

/// The text at the foot of the page. What stands before the first `//` is its label, in dots.
#[derive(Serialize)]
struct Note<'a> {
    label: Option<Lettering<'a>>,
    text: &'a str,
}

impl<'a> From<&'a str> for Note<'a> {
    fn from(note: &'a str) -> Self {
        note.split_once(" // ")
            .and_then(|(label, text)| Some((Lettering::of(label)?, text)))
            .map_or(
                Self {
                    label: None,
                    text: note,
                },
                |(label, text)| Self {
                    label: Some(label),
                    text,
                },
            )
    }
}

impl<'a> From<&'a owners::Model> for Owner<'a> {
    fn from(owner: &'a owners::Model) -> Self {
        Self {
            handle: &owner.handle,
            tagline: &owner.tagline,
            badge: Lettering::of(&owner.badge),
            note: owner.note.as_str().into(),
        }
    }
}

/// The few words above the links.
#[derive(Serialize)]
pub struct Intro<'a> {
    title: &'a str,
    text: &'a str,
}

impl<'a> From<&'a owners::Model> for Intro<'a> {
    fn from(owner: &'a owners::Model) -> Self {
        Self {
            title: &owner.intro_title,
            text: &owner.intro_text,
        }
    }
}

/// One of the large cards above the links.
#[derive(Serialize)]
pub struct HeroCard<'a> {
    label: Option<Lettering<'a>>,
    title: &'a str,
    text: &'a str,
    url: &'a str,
    action: &'a str,
    symbol: &'static Symbol,
    /// Characters in the title, so that a long one can be set smaller.
    length: usize,
}

impl<'a> From<&'a hero::HeroCard> for HeroCard<'a> {
    fn from(card: &'a hero::HeroCard) -> Self {
        Self {
            label: Lettering::of(&card.label),
            title: &card.title,
            text: &card.text,
            url: &card.url,
            action: &card.action,
            symbol: art().symbols.get(&card.symbol),
            length: card.title.chars().count(),
        }
    }
}

/// A card and its place in the deck.
#[derive(Debug, Serialize)]
pub struct Slot<'a> {
    pub name: &'a str,
    pub href: String,
    pub label: &'a str,
    pub symbol: &'static Symbol,
    pub size: &'a str,
    /// Takes a whole row on a phone.
    pub row: bool,
    /// How many cards lie below this one.
    pub depth: usize,
    /// The z-index. It starts above everything else on the page.
    pub order: usize,
    /// Characters in the name, so that a long one can be set smaller.
    pub length: usize,
}

pub fn slots(links: &[links::Model]) -> Vec<Slot<'_>> {
    links
        .iter()
        .zip(rows(links))
        .enumerate()
        .map(|(index, (link, row))| Slot {
            name: &link.name,
            href: format!("/go/{}", link.slug),
            label: &link.label,
            symbol: art().symbols.get(&link.symbol),
            size: &link.size,
            row,
            depth: links.len() - 1 - index,
            order: links.len() - index + 10,
            length: link.name.chars().count(),
        })
        .collect()
}

/// Which cards take a whole row of the two columns on a phone.
///
/// Large cards and long names need one. The others go side by side, and where an odd number of
/// them stands together, the first one takes a row as well, so there is never a gap.
fn rows(links: &[links::Model]) -> Vec<bool> {
    let mut rows: Vec<_> = links
        .iter()
        .map(|link| link.size != "small" || link.name.chars().count() > 13)
        .collect();
    for run in rows.chunk_by_mut(|left, right| left == right) {
        if run.len() % 2 == 1 {
            run[0] = true;
        }
    }
    rows
}

/// The symbols on the closed deck.
pub fn stack(links: &[links::Model]) -> Vec<&'static Symbol> {
    stack_names(links)
        .into_iter()
        .map(|name| art().symbols.get(name))
        .collect()
}

/// Up to three symbols by name, the lowest first, so the first link lies on top.
pub fn stack_names<'a>(links: impl IntoIterator<Item = &'a links::Model>) -> Vec<&'static str> {
    let mut names: Vec<_> = links
        .into_iter()
        .take(3)
        .map(|link| art().symbols.known_name(&link.symbol))
        .collect();
    names.reverse();
    names
}

#[cfg(test)]
mod tests {
    use sea_orm::prelude::DateTimeWithTimeZone;
    use serde_json::json;

    use super::{rows, slots, stack_names};
    use crate::{deck::art, models::links};

    fn card(name: &str, size: &str) -> links::Model {
        links::Model {
            created_at: DateTimeWithTimeZone::default(),
            updated_at: DateTimeWithTimeZone::default(),
            id: 0,
            name: name.to_string(),
            slug: name.to_lowercase(),
            url: "https://example.com/".to_string(),
            label: "Photos".to_string(),
            symbol: "camera".to_string(),
            size: size.to_string(),
            position: 0,
            hidden: false,
            clicks: 0,
        }
    }

    fn small(name: &str) -> links::Model {
        card(name, "small")
    }

    fn with_symbol(symbol: &str) -> links::Model {
        links::Model {
            symbol: symbol.to_string(),
            ..small("Reddit")
        }
    }

    #[test]
    fn two_small_cards_share_a_row() {
        assert_eq!(rows(&[small("One"), small("Two")]), [false, false]);
    }

    #[test]
    fn the_first_of_an_odd_number_of_small_cards_takes_a_row() {
        assert_eq!(rows(&[small("One")]), [true]);
        assert_eq!(
            rows(&[small("One"), small("Two"), small("Three")]),
            [true, false, false]
        );
    }

    #[test]
    fn a_large_card_takes_a_row() {
        assert_eq!(
            rows(&[card("One", "wide"), card("Two", "full")]),
            [true, true]
        );
    }

    #[test]
    fn a_name_of_more_than_13_characters_takes_a_row() {
        let (short, long) = (small("Thirteen char"), small("Fourteen chars"));
        assert_eq!(rows(&[short.clone(), short]), [false, false]);
        assert_eq!(rows(&[long.clone(), long]), [true, true]);
    }

    #[test]
    fn small_cards_are_counted_from_one_large_card_to_the_next() {
        let cards = [
            small("One"),
            card("Two", "wide"),
            small("Three"),
            small("Four"),
            card("Five", "full"),
            small("Six"),
            small("Seven"),
            small("Eight"),
        ];
        assert_eq!(
            rows(&cards),
            [true, true, false, false, true, true, false, false]
        );
    }

    #[test]
    fn a_card_lies_above_the_ones_after_it() {
        let cards = [small("One"), small("Two"), small("Three")];
        let places: Vec<_> = slots(&cards)
            .iter()
            .map(|slot| (slot.depth, slot.order))
            .collect();
        assert_eq!(places, [(2, 13), (1, 12), (0, 11)]);
    }

    #[test]
    fn a_slot_has_what_the_templates_read() {
        let camera = serde_json::to_value(art().symbols.get("camera")).unwrap();
        assert_eq!(
            serde_json::to_value(slots(&[card("Élan", "wide")])).unwrap(),
            json!([{
                "name": "Élan",
                "href": "/go/élan",
                "label": "Photos",
                "symbol": camera,
                "size": "wide",
                "row": true,
                "depth": 0,
                "order": 11,
                "length": 4,
            }])
        );
    }

    #[test]
    fn the_closed_deck_shows_the_first_three_links_from_the_bottom_up() {
        let cards = ["camera", "robot", "book", "code"].map(with_symbol);
        assert_eq!(stack_names(&cards), ["book", "robot", "camera"]);
        assert_eq!(stack_names(&cards[..1]), ["camera"]);
        assert_eq!(stack_names(&[]), [""; 0]);
    }
}
