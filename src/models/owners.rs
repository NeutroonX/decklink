//! The one person this page belongs to.

use loco_rs::hash;
use sea_orm::{
    ActiveValue::Set,
    DatabaseConnection, IntoActiveModel,
    entity::prelude::*,
    prelude::{ChronoUtc, async_trait::async_trait},
};
use serde::Deserialize;

pub use super::_entities::owners::{ActiveModel, Column, Entity, Model};
use super::{
    hero::Hero,
    refusal::{FieldErrors, Message, Refusal, trimmed},
};
use crate::deck::matrix;

/// What the owner changes on the page around the links. What is left out stays as it is.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct PageChanges {
    pub handle: Option<String>,
    /// The line under the handle.
    pub tagline: Option<String>,
    /// A few characters in dots, on the right side of the header.
    pub badge: Option<String>,
    pub intro_title: Option<String>,
    pub intro_text: Option<String>,
    pub hero: Option<Hero>,
    /// The text at the foot of the page.
    pub note: Option<String>,
    /// The colours of every page.
    pub theme: Option<String>,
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
    /// The first migration adds the owner, so a missing row is an error.
    pub async fn the_owner(db: &impl ConnectionTrait) -> Result<Self, DbErr> {
        Entity::find()
            .one(db)
            .await?
            .ok_or_else(|| DbErr::RecordNotFound("the owner".to_string()))
    }

    pub async fn find_by_session_key(
        db: &impl ConnectionTrait,
        key: &str,
    ) -> Result<Option<Self>, DbErr> {
        Entity::find()
            .filter(Column::SessionKey.eq(key))
            .one(db)
            .await
    }

    /// Checks every field before answering, so the owner hears about all problems at once.
    pub async fn change_page(
        self,
        db: &DatabaseConnection,
        new: &PageChanges,
    ) -> Result<Self, Refusal> {
        let mut owner = self.into_active_model();
        let mut errors = FieldErrors::default();
        let mut check = |name, input: &Option<String>, rule, column| {
            errors.check(name, input.as_deref(), rule, column);
        };
        check("handle", &new.handle, handle, &mut owner.handle);
        check("tagline", &new.tagline, tagline, &mut owner.tagline);
        check("badge", &new.badge, badge, &mut owner.badge);
        check(
            "intro_title",
            &new.intro_title,
            intro_title,
            &mut owner.intro_title,
        );
        check(
            "intro_text",
            &new.intro_text,
            intro_text,
            &mut owner.intro_text,
        );
        check("note", &new.note, note, &mut owner.note);
        check("theme", &new.theme, theme, &mut owner.theme);
        if let Some(hero) = &new.hero {
            owner.hero = Set(hero.checked(&mut errors));
        }
        errors.finish()?;
        Ok(owner.update(db).await?)
    }

    /// Decides how every visitor sees the deck.
    pub async fn set_view(self, db: &DatabaseConnection, new: &str) -> Result<Self, Refusal> {
        let mut owner = self.into_active_model();
        let mut errors = FieldErrors::default();
        errors.check("view", Some(new), view, &mut owner.view);
        errors.finish()?;
        Ok(owner.update(db).await?)
    }

    /// Stores a new password. The new session key ends every session that carries the old one.
    pub async fn set_password(
        self,
        db: &DatabaseConnection,
        password: &str,
    ) -> Result<Self, Refusal> {
        if password.chars().count() < 10 {
            return Err(FieldErrors::of("password", "Use at least 10 characters.").into());
        }
        let mut owner = self.into_active_model();
        owner.password_hash = Set(Some(
            hash::hash_password(password).map_err(Refusal::Failed)?,
        ));
        owner.session_key = Set(hash::random_string(32));
        Ok(owner.update(db).await?)
    }
}

fn handle(input: &str) -> Result<String, Message> {
    let handle = trimmed(input, 32, "Keep the handle to 32 characters.")?;
    if handle.is_empty() {
        Err("The handle cannot be empty.")
    } else {
        Ok(handle)
    }
}

fn tagline(input: &str) -> Result<String, Message> {
    trimmed(input, 80, "Keep the tagline to 80 characters.")
}

fn intro_title(input: &str) -> Result<String, Message> {
    trimmed(input, 40, "Keep the title to 40 characters.")
}

fn intro_text(input: &str) -> Result<String, Message> {
    trimmed(input, 280, "Keep the text to 280 characters.")
}

fn badge(input: &str) -> Result<String, Message> {
    let badge = trimmed(input, 16, "Keep the badge to 16 characters.")?;
    if matrix::has_dots_for(&badge) {
        Ok(badge)
    } else {
        Err("The badge can only have plain letters, digits and signs.")
    }
}

fn note(input: &str) -> Result<String, Message> {
    trimmed(input, 240, "Keep the note to 240 characters.")
}

fn view(input: &str) -> Result<String, Message> {
    match input {
        "list" | "grid" => Ok(input.to_string()),
        _ => Err("The view is list or grid."),
    }
}

fn theme(input: &str) -> Result<String, Message> {
    match input {
        "white" | "black" => Ok(input.to_string()),
        _ => Err("The theme is white or black."),
    }
}
