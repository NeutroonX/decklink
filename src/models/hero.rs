//! The hero cards: what the owner points at above the links, such as their latest post.

use sea_orm::FromJsonQueryResult;
use serde::{Deserialize, Serialize};

use super::{
    links::{known_symbol, web_address},
    refusal::{FieldErrors, Message, trimmed},
};
use crate::deck::matrix;

const MOST_CARDS: usize = 8;

/// All hero cards, first to last. They are few and always saved together, so they are one value.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, FromJsonQueryResult)]
pub struct Hero(pub Vec<HeroCard>);

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct HeroCard {
    /// What kind of thing it is, in dots, like "LATEST POST".
    pub label: String,
    pub title: String,
    pub text: String,
    pub url: String,
    /// The last line of the card, like "Read on Substack".
    pub action: String,
    pub symbol: String,
}

impl Hero {
    /// The cards with every field put through its rule. A broken rule is noted under the number of
    /// the card and the name of the field, like `hero.0.title`.
    #[must_use]
    pub fn checked(&self, errors: &mut FieldErrors) -> Self {
        if self.0.len() > MOST_CARDS {
            errors.add("hero", "Keep it to 8 hero cards.");
            return Self::default();
        }
        let cards = self.0.iter().enumerate().map(|(index, card)| {
            let mut check = |field, input: &str, rule: fn(&str) -> Result<String, Message>| {
                rule(input).unwrap_or_else(|message| {
                    errors.add(format!("hero.{index}.{field}"), message);
                    String::new()
                })
            };
            HeroCard {
                label: check("label", &card.label, label),
                title: check("title", &card.title, title),
                text: check("text", &card.text, text),
                url: check("url", &card.url, web_address),
                action: check("action", &card.action, action),
                symbol: check("symbol", &card.symbol, known_symbol),
            }
        });
        Self(cards.collect())
    }
}

fn label(input: &str) -> Result<String, Message> {
    let label = trimmed(input, 20, "Keep the label to 20 characters.")?;
    if matrix::has_dots_for(&label) {
        Ok(label)
    } else {
        Err("The label can only have plain letters, digits and signs.")
    }
}

fn title(input: &str) -> Result<String, Message> {
    let title = trimmed(input, 60, "Keep the title to 60 characters.")?;
    if title.is_empty() {
        Err("Give the card a title.")
    } else {
        Ok(title)
    }
}

fn text(input: &str) -> Result<String, Message> {
    trimmed(input, 120, "Keep the text to 120 characters.")
}

fn action(input: &str) -> Result<String, Message> {
    trimmed(input, 32, "Keep the button text to 32 characters.")
}
