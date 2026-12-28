//! Who came to the page, without knowing who it was.

use sea_orm::{ActiveValue::Set, QuerySelect, entity::prelude::*, sea_query::ExprTrait};
use serde::Serialize;

pub use super::_entities::visits::{ActiveModel, Column, Entity, Model};

/// Whoever comes back within half an hour is still on the same visit. So a reload does not count,
/// nor does the way back from a link.
const PAUSE: i64 = 30 * 60;

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Count {
    pub visits: i64,
    pub people: i64,
}

impl ActiveModelBehavior for ActiveModel {}

impl Model {
    /// The visitor opened the page at `now`, in Unix seconds.
    pub async fn record(db: &impl ConnectionTrait, visitor: &str, now: i64) -> Result<(), DbErr> {
        let same_visit = Entity::update_many()
            .col_expr(Column::Seen, Expr::value(now))
            .filter(Column::Visitor.eq(visitor))
            .filter(Column::Seen.gt(now - PAUSE))
            .exec(db)
            .await?;
        if same_visit.rows_affected == 0 {
            let visit = ActiveModel {
                visitor: Set(visitor.to_string()),
                started: Set(now),
                seen: Set(now),
                ..Default::default()
            };
            visit.insert(db).await?;
        }
        Ok(())
    }

    /// The visits that started at `since` or later, in Unix seconds.
    pub async fn count(db: &impl ConnectionTrait, since: i64) -> Result<Count, DbErr> {
        let counted = Entity::find()
            .select_only()
            .expr(Expr::col(Column::Id).count())
            .expr(Expr::col(Column::Visitor).count_distinct())
            .filter(Column::Started.gte(since))
            .into_tuple()
            .one(db)
            .await?;
        let (visits, people) = counted.unwrap_or_default();
        Ok(Count { visits, people })
    }
}
