use sea_orm_migration::{
    prelude::*,
    schema::{big_integer, pk_auto, string},
};

#[derive(DeriveMigrationName)]
pub struct Migration;

/// One row for each visit to the page. The times are in Unix seconds, which `SQLite` and Postgres
/// compare in the same way.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m.create_table(
            Table::create()
                .table("visits")
                .col(pk_auto("id").big_integer())
                .col(string("visitor"))
                .col(big_integer("started"))
                .col(big_integer("seen"))
                .take(),
        )
        .await?;
        m.create_index(
            Index::create()
                .name("idx-visits-visitor-seen")
                .table("visits")
                .col("visitor")
                .col("seen")
                .take(),
        )
        .await
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m.drop_table(Table::drop().table("visits").take()).await
    }
}
