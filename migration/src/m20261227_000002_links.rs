use loco_rs::schema::{ColType, create_table, drop_table};
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        create_table(
            m,
            "links",
            &[
                ("id", ColType::PkAuto),
                ("name", ColType::String),
                ("slug", ColType::StringUniq),
                ("url", ColType::Text),
                ("label", ColType::String),
                ("symbol", ColType::String),
                ("size", ColType::String),
                ("position", ColType::BigInteger),
                ("hidden", ColType::BooleanWithDefault(false)),
                ("clicks", ColType::BigIntegerWithDefault(0)),
            ],
            &[],
        )
        .await
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "links").await
    }
}
