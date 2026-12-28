//! The links, the owner, what the owner put on the page and who came to see it, with their rules.

use migration::{Migrator, MigratorTrait};
use sea_orm::{DatabaseConnection, DbErr};

pub mod hero;
pub mod links;
pub mod owners;
pub mod refusal;
pub mod visits;

// sea-orm writes `pub enum Relation {}` for tables with no relations, and `cargo loco db entities`
// rewrites those files, so the allow lives here.
#[allow(clippy::empty_enums)]
pub mod _entities;

/// Creates the tables, or brings them up to date.
///
/// Loco does this when the server starts, but not before a command in the terminal. That can be the
/// first thing to run on a new server.
pub async fn update_tables(db: &DatabaseConnection) -> Result<(), DbErr> {
    if Migrator::get_pending_migrations(db).await?.is_empty() {
        return Ok(());
    }
    Migrator::up(db, None).await
}
