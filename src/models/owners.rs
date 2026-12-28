//! The one person this page belongs to.

use loco_rs::hash;
use sea_orm::{
    ActiveValue::Set,
    DatabaseConnection, IntoActiveModel,
    entity::prelude::*,
    prelude::{ChronoUtc, async_trait::async_trait},
};

pub use super::_entities::owners::{ActiveModel, Column, Entity, Model};
use super::refusal::{FieldErrors, Message, Refusal, trimmed};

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

    /// Changes the handle, the tagline or both.
    pub async fn set_profile(
        self,
        db: &DatabaseConnection,
        new_handle: Option<&str>,
        new_tagline: Option<&str>,
    ) -> Result<Self, Refusal> {
        let mut owner = self.into_active_model();
        let mut errors = FieldErrors::default();
        errors.check("handle", new_handle, handle, &mut owner.handle);
        errors.check("tagline", new_tagline, tagline, &mut owner.tagline);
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
