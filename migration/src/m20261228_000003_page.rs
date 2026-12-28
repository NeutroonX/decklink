use sea_orm_migration::{prelude::*, schema::string};

#[derive(DeriveMigrationName)]
pub struct Migration;

/// What the owner decides about the page besides the title and the line under it.
fn columns() -> [ColumnDef; 6] {
    [
        string("view").default("list").take(),
        string("badge").default("").take(),
        string("intro_title").default("").take(),
        string("intro_text").default("").take(),
        string("note").default("").take(),
        ColumnDef::new("hero")
            .json_binary()
            .not_null()
            .default("[]")
            .take(),
    ]
}

/// SQLite changes one column at a time.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        for column in columns() {
            m.alter_table(Table::alter().table("owners").add_column(column).take())
                .await?;
        }
        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        for column in columns() {
            let name = column.get_column_name();
            m.alter_table(Table::alter().table("owners").drop_column(name).take())
                .await?;
        }
        Ok(())
    }
}
