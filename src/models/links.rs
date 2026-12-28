//! The links, which are the cards of the deck.

use std::collections::HashSet;

use sea_orm::{
    ActiveValue::Set,
    DatabaseConnection, DatabaseTransaction, DbBackend, IntoActiveModel, QueryOrder, QuerySelect,
    SqliteTransactionMode, TransactionOptions, TransactionTrait,
    entity::prelude::*,
    prelude::{ChronoUtc, async_trait::async_trait},
    sea_query::ExprTrait,
};
use serde::Deserialize;
use url::{ParseError, Url};

pub use super::_entities::links::{ActiveModel, Column, Entity, Model};
use super::refusal::{FieldErrors, Message, Refusal, trimmed};
use crate::deck::symbol;

/// A card's width in the grid view: one, two or three columns.
const SIZES: [&str; 3] = ["small", "wide", "full"];

/// What the owner fills in for a new link. A field left out is empty, and its rule answers that.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct NewLink {
    pub name: String,
    pub url: String,
    pub label: String,
    pub symbol: String,
}

/// What the owner changes on a link. A field left out stays as it is.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct LinkChanges {
    pub name: Option<String>,
    pub url: Option<String>,
    pub label: Option<String>,
    pub symbol: Option<String>,
    pub size: Option<String>,
    pub hidden: Option<bool>,
}

impl From<NewLink> for LinkChanges {
    fn from(link: NewLink) -> Self {
        Self {
            name: Some(link.name),
            url: Some(link.url),
            label: Some(link.label),
            symbol: Some(link.symbol),
            ..Self::default()
        }
    }
}

impl LinkChanges {
    /// Checks every field before answering, so the owner hears about all problems at once.
    fn write_to(&self, card: &mut ActiveModel) -> Result<(), FieldErrors> {
        let mut errors = FieldErrors::default();
        errors.check("name", self.name.as_deref(), name, &mut card.name);
        errors.check("url", self.url.as_deref(), web_address, &mut card.url);
        errors.check("label", self.label.as_deref(), label, &mut card.label);
        errors.check(
            "symbol",
            self.symbol.as_deref(),
            known_symbol,
            &mut card.symbol,
        );
        errors.check("size", self.size.as_deref(), size, &mut card.size);
        if let Some(hidden) = self.hidden {
            card.hidden = Set(hidden);
        }
        errors.finish()
    }
}

#[async_trait]
impl ActiveModelBehavior for ActiveModel {
    async fn before_save<C: ConnectionTrait>(
        mut self,
        _db: &C,
        insert: bool,
    ) -> Result<Self, DbErr> {
        if !insert {
            self.updated_at = Set(ChronoUtc::now().into());
        }
        Ok(self)
    }
}

impl Model {
    /// Every card, first to last.
    pub async fn deck(db: &impl ConnectionTrait) -> Result<Vec<Self>, DbErr> {
        Entity::find().order_by_asc(Column::Position).all(db).await
    }

    /// The cards a visitor sees, first to last.
    pub async fn visible(db: &impl ConnectionTrait) -> Result<Vec<Self>, DbErr> {
        Entity::find()
            .filter(Column::Hidden.eq(false))
            .order_by_asc(Column::Position)
            .all(db)
            .await
    }

    pub async fn find_by_id(db: &impl ConnectionTrait, id: i64) -> Result<Option<Self>, DbErr> {
        Entity::find_by_id(id).one(db).await
    }

    pub async fn find_visible(
        db: &impl ConnectionTrait,
        slug: &str,
    ) -> Result<Option<Self>, DbErr> {
        Entity::find()
            .filter(Column::Slug.eq(slug))
            .filter(Column::Hidden.eq(false))
            .one(db)
            .await
    }

    /// Adds a card at the end of the deck.
    pub async fn add(db: &DatabaseConnection, link: NewLink) -> Result<Self, Refusal> {
        let slug = slug_of(&link.name);
        let mut card = ActiveModel {
            size: Set(SIZES[0].to_string()),
            ..Default::default()
        };
        LinkChanges::from(link).write_to(&mut card)?;

        let transaction = begin(db).await?;
        let last = Entity::find()
            .order_by_desc(Column::Position)
            .one(&transaction)
            .await?;
        card.position = Set(last.map_or(0, |last| last.position + 1));
        card.slug = Set(free_slug(&transaction, slug).await?);
        let card = card.insert(&transaction).await?;
        transaction.commit().await?;
        Ok(card)
    }

    pub async fn change(
        self,
        db: &DatabaseConnection,
        changes: &LinkChanges,
    ) -> Result<Self, Refusal> {
        let mut card = self.into_active_model();
        changes.write_to(&mut card)?;
        match card.update(db).await {
            Err(DbErr::RecordNotUpdated) => Err(Refusal::Gone),
            saved => Ok(saved?),
        }
    }

    /// Takes the card out of the deck and closes the gap.
    pub async fn remove(self, db: &DatabaseConnection) -> Result<(), Refusal> {
        let transaction = begin(db).await?;
        // The card may have moved since it was read, so the gap is where the database says.
        let removed = Entity::delete_by_id(self.id)
            .exec_with_returning(&transaction)
            .await?
            .ok_or(Refusal::Gone)?;
        Entity::update_many()
            .col_expr(Column::Position, Expr::col(Column::Position).sub(1))
            .filter(Column::Position.gt(removed.position))
            .exec(&transaction)
            .await?;
        Ok(transaction.commit().await?)
    }

    /// Puts the deck in the order of `ids`, which must name every card exactly once.
    pub async fn reorder(db: &DatabaseConnection, ids: &[i64]) -> Result<(), Refusal> {
        let transaction = begin(db).await?;
        let mut cards: Vec<i64> = Entity::find()
            .select_only()
            .column(Column::Id)
            .into_tuple()
            .all(&transaction)
            .await?;
        let mut asked = ids.to_vec();
        cards.sort_unstable();
        asked.sort_unstable();
        if asked != cards {
            return Err(Refusal::OtherDeck);
        }

        for (position, id) in (0_i64..).zip(ids) {
            Entity::update_many()
                .col_expr(Column::Position, Expr::value(position))
                .filter(Column::Id.eq(*id))
                .exec(&transaction)
                .await?;
        }
        Ok(transaction.commit().await?)
    }

    /// One more visit. The database does the adding, so visits at the same moment all count.
    pub async fn count_click(&self, db: &impl ConnectionTrait) -> Result<(), DbErr> {
        Entity::update_many()
            .col_expr(Column::Clicks, Expr::col(Column::Clicks).add(1))
            .filter(Column::Id.eq(self.id))
            .exec(db)
            .await?;
        Ok(())
    }
}

/// Starts a change that first reads the deck. It waits for its turn to write before it reads, so
/// nobody else can change the deck in between.
async fn begin(db: &DatabaseConnection) -> Result<DatabaseTransaction, DbErr> {
    let transaction = db
        .begin_with_options(TransactionOptions {
            sqlite_transaction_mode: Some(SqliteTransactionMode::Immediate),
            ..TransactionOptions::default()
        })
        .await?;
    if transaction.get_database_backend() == DbBackend::Postgres {
        let turn = "LOCK TABLE links IN SHARE ROW EXCLUSIVE MODE";
        transaction.execute_unprepared(turn).await?;
    }
    Ok(transaction)
}

fn name(input: &str) -> Result<String, Message> {
    let name = trimmed(input, 24, "Keep the name to 24 characters.")?;
    if name.is_empty() {
        Err("Give the link a name.")
    } else {
        Ok(name)
    }
}

fn label(input: &str) -> Result<String, Message> {
    trimmed(input, 24, "Keep the small text to 24 characters.")
}

pub(super) fn known_symbol(input: &str) -> Result<String, Message> {
    if symbol::is_for_links(input) {
        Ok(input.to_string())
    } else {
        Err("Pick one of the symbols.")
    }
}

fn size(input: &str) -> Result<String, Message> {
    if SIZES.contains(&input) {
        Ok(input.to_string())
    } else {
        Err("Pick small, wide or full.")
    }
}

/// Only web pages are stored, so a card can never start a script or a program.
pub(super) fn web_address(input: &str) -> Result<String, Message> {
    let address = match Url::parse(input) {
        Err(ParseError::RelativeUrlWithoutBase) => without_scheme(input),
        parsed => parsed.ok(),
    };
    let address = address
        .filter(|address| matches!(address.scheme(), "http" | "https") && address.has_host())
        .ok_or("Use a web address, like https://example.com.")?;
    if !address.username().is_empty() || address.password().is_some() {
        return Err("Leave the user name and password out of the address.");
    }
    if address.as_str().len() > 2048 {
        return Err("Keep the address to 2048 characters.");
    }
    Ok(address.into())
}

/// People write `instagram.com/you` for `https://instagram.com/you`. A word without a dot is no
/// address.
fn without_scheme(input: &str) -> Option<Url> {
    let address = Url::parse(&format!("https://{}", input.trim())).ok()?;
    address.host_str()?.contains('.').then_some(address)
}

/// The part after `/go/`: the name in lower case ASCII, with a hyphen for everything else.
fn slug_of(name: &str) -> String {
    let words: Vec<_> = name
        .split(|letter: char| !letter.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect();
    if words.is_empty() {
        "link".to_string()
    } else {
        words.join("-").to_ascii_lowercase()
    }
}

/// The slug itself, or the first of `slug-2`, `slug-3` and so on that no other card has.
async fn free_slug(db: &impl ConnectionTrait, wanted: String) -> Result<String, DbErr> {
    let taken: HashSet<String> = Entity::find()
        .select_only()
        .column(Column::Slug)
        .filter(Column::Slug.starts_with(&wanted))
        .into_tuple()
        .all(db)
        .await?
        .into_iter()
        .collect();

    let mut slug = wanted.clone();
    let mut number = 1;
    while taken.contains(&slug) {
        number += 1;
        slug = format!("{wanted}-{number}");
    }
    Ok(slug)
}

#[cfg(test)]
mod tests {
    use super::{label, name, slug_of, web_address};

    #[test]
    fn a_name_has_1_to_24_characters() {
        assert_eq!(name("  Reddit "), Ok("Reddit".to_string()));
        assert_eq!(name(&"é".repeat(24)), Ok("é".repeat(24)));
        assert_eq!(
            name(&"é".repeat(25)),
            Err("Keep the name to 24 characters.")
        );
        assert_eq!(name("   "), Err("Give the link a name."));
    }

    #[test]
    fn a_label_has_0_to_24_characters() {
        assert_eq!(label("  "), Ok(String::new()));
        assert_eq!(label(&"é".repeat(24)), Ok("é".repeat(24)));
        assert_eq!(
            label(&"é".repeat(25)),
            Err("Keep the small text to 24 characters.")
        );
    }

    #[test]
    fn an_address_is_stored_in_its_normal_form() {
        for (typed, stored) in [
            (
                "https://www.reddit.com/user/you",
                "https://www.reddit.com/user/you",
            ),
            (" HTTP://Example.COM ", "http://example.com/"),
            ("https://example.com:443/a b", "https://example.com/a%20b"),
            ("https://bücher.example", "https://xn--bcher-kva.example/"),
        ] {
            assert_eq!(web_address(typed), Ok(stored.to_string()), "{typed}");
        }
    }

    #[test]
    fn an_address_without_a_scheme_is_https() {
        for (typed, stored) in [
            ("instagram.com/you", "https://instagram.com/you"),
            (" www.goodreads.com ", "https://www.goodreads.com/"),
            ("//example.com", "https://example.com/"),
        ] {
            assert_eq!(web_address(typed), Ok(stored.to_string()), "{typed}");
        }
    }

    #[test]
    fn anything_but_a_web_page_is_refused() {
        for typed in [
            "",
            "instagram",
            "https://",
            "https://exa mple.com",
            "ftp://example.com",
            "file:///etc/passwd",
            "mailto:you@example.com",
            "javascript:alert(1)",
            " JavaScript:alert(1)",
            "java\nscript:alert(1)",
            "data:text/html,<script>alert(1)</script>",
        ] {
            assert_eq!(
                web_address(typed),
                Err("Use a web address, like https://example.com."),
                "{typed}"
            );
        }
    }

    #[test]
    fn an_address_with_a_user_or_a_password_is_refused() {
        for typed in [
            "https://you@example.com",
            "https://you:secret@example.com",
            "https://:secret@example.com",
            "you@example.com",
        ] {
            assert_eq!(
                web_address(typed),
                Err("Leave the user name and password out of the address."),
                "{typed}"
            );
        }
    }

    #[test]
    fn an_address_has_at_most_2048_characters() {
        let site = "https://example.com/";
        let longest = site.to_string() + &"a".repeat(2048 - site.len());
        assert_eq!(web_address(&longest), Ok(longest.clone()));
        assert_eq!(
            web_address(&(longest + "a")),
            Err("Keep the address to 2048 characters.")
        );
    }

    #[test]
    fn a_slug_is_the_name_in_plain_letters_and_digits() {
        for (name, slug) in [
            ("Instagram", "instagram"),
            ("My  photo-blog!", "my-photo-blog"),
            ("(Café) 24", "caf-24"),
            ("写真", "link"),
            ("...", "link"),
        ] {
            assert_eq!(slug_of(name), slug, "{name}");
        }
    }
}
