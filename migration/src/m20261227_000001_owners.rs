use loco_rs::{
    hash::random_string,
    schema::{ColType, create_table, drop_table},
};
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    /// All or nothing. Two programs may open a new database at the same moment, and each would add
    /// an owner.
    fn use_transaction(&self) -> Option<bool> {
        Some(true)
    }

    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        create_table(
            m,
            "owners",
            &[
                ("id", ColType::PkAuto),
                ("handle", ColType::String),
                ("tagline", ColType::String),
                ("password_hash", ColType::StringNull),
                ("session_key", ColType::String),
            ],
            &[],
        )
        .await?;

        // There is always exactly one owner, so the row comes with the table.
        m.execute(
            Query::insert()
                .into_table("owners")
                .columns(["handle", "tagline", "session_key"])
                .values_panic([
                    "[YOUR HANDLE]".into(),
                    "My photos, my threads, my bookshelf.".into(),
                    random_string(32).into(),
                ])
                .to_owned(),
        )
        .await
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "owners").await
    }
}
