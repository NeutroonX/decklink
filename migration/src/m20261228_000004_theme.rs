use sea_orm_migration::{prelude::*, schema::string};

#[derive(DeriveMigrationName)]
pub struct Migration;

/// The owner picks the colours of the page, for every visitor.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        let theme = string("theme").default("white").take();
        m.alter_table(Table::alter().table("owners").add_column(theme).take())
            .await
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m.alter_table(Table::alter().table("owners").drop_column("theme").take())
            .await
    }
}
