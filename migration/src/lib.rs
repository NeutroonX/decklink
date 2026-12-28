//! The database schema, one file per step.

pub use sea_orm_migration::prelude::*;

mod m20261227_000001_owners;
mod m20261227_000002_links;
mod m20261228_000003_page;
mod m20261228_000004_theme;
mod m20261228_000005_visits;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20261227_000001_owners::Migration),
            Box::new(m20261227_000002_links::Migration),
            Box::new(m20261228_000003_page::Migration),
            Box::new(m20261228_000004_theme::Migration),
            Box::new(m20261228_000005_visits::Migration),
        ]
    }
}
