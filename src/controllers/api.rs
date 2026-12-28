//! The JSON API behind the console. Only the owner can use it.

use axum::{Json, extract::Query, http::StatusCode, middleware::map_response};
use loco_rs::{controller::Routes, prelude::*};
use serde::Deserialize;

use crate::{
    caching,
    extractors::{body::Body, link::AnyLink, owner::SignedIn},
    models::{
        links::{self, LinkChanges, NewLink},
        owners::PageChanges,
        refusal::Refusal,
        visits,
    },
    views::{link::Link, visits::Visits},
};

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/console/api")
        .add("/view", put(show))
        .add("/page", patch(change_page))
        .add("/visits", get(count_visits))
        .add("/links", post(add))
        .add("/links/order", put(reorder))
        .add("/links/{id}", patch(change).delete(remove))
        .layer(map_response(caching::never))
}

/// True for an address that is answered in JSON, even when there is nothing.
pub fn answers(path: &str) -> bool {
    path.starts_with("/console/api/")
}

#[derive(Deserialize)]
struct Shown {
    view: String,
}

/// Changes how visitors see the deck.
#[debug_handler]
async fn show(
    CurrentUser(owner): SignedIn,
    State(ctx): State<AppContext>,
    Body(shown): Body<Shown>,
) -> Result<StatusCode, Problem> {
    owner.set_view(&ctx.db, &shown.view).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[debug_handler]
async fn change_page(
    CurrentUser(owner): SignedIn,
    State(ctx): State<AppContext>,
    Body(changes): Body<PageChanges>,
) -> Result<StatusCode, Problem> {
    owner.change_page(&ctx.db, &changes).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct Today {
    since: i64,
}

/// How many came today and in all. Only the browser of the owner knows when their day began.
#[debug_handler]
async fn count_visits(
    _: SignedIn,
    State(ctx): State<AppContext>,
    Query(today): Query<Today>,
) -> Result<Json<Visits>> {
    Ok(Json(Visits {
        today: visits::Model::count(&ctx.db, today.since).await?,
        all: visits::Model::count(&ctx.db, 0).await?,
    }))
}

#[debug_handler]
async fn add(
    _: SignedIn,
    State(ctx): State<AppContext>,
    Body(link): Body<NewLink>,
) -> Result<(StatusCode, Json<Link>), Problem> {
    let link = links::Model::add(&ctx.db, link).await?;
    Ok((StatusCode::CREATED, Json(link.into())))
}

#[debug_handler]
async fn change(
    _: SignedIn,
    AnyLink(link): AnyLink,
    State(ctx): State<AppContext>,
    Body(changes): Body<LinkChanges>,
) -> Result<Json<Link>, Problem> {
    let link = link.change(&ctx.db, &changes).await?;
    Ok(Json(link.into()))
}

#[debug_handler]
async fn remove(
    _: SignedIn,
    AnyLink(link): AnyLink,
    State(ctx): State<AppContext>,
) -> Result<StatusCode, Problem> {
    link.remove(&ctx.db).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct Order {
    ids: Vec<i64>,
}

#[debug_handler]
async fn reorder(
    _: SignedIn,
    State(ctx): State<AppContext>,
    Body(order): Body<Order>,
) -> Result<StatusCode, Problem> {
    links::Model::reorder(&ctx.db, &order.ids).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Everything the API answers that is not a success.
#[derive(Debug)]
pub enum Problem {
    Unreadable(StatusCode),
    NotFound,
    Refused(Refusal),
}

impl From<Refusal> for Problem {
    fn from(refusal: Refusal) -> Self {
        Self::Refused(refusal)
    }
}

impl IntoResponse for Problem {
    fn into_response(self) -> Response {
        let error = |status: StatusCode, name| (status, Json(data!({"error": name})));
        match self {
            Self::Unreadable(status) => error(status, "bad_request").into_response(),
            Self::NotFound | Self::Refused(Refusal::Gone) => {
                error(StatusCode::NOT_FOUND, "not_found").into_response()
            }
            Self::Refused(Refusal::Invalid(errors)) => {
                let body = Json(data!({"errors": errors}));
                (StatusCode::UNPROCESSABLE_ENTITY, body).into_response()
            }
            Self::Refused(Refusal::OtherDeck) => {
                error(StatusCode::CONFLICT, "conflict").into_response()
            }
            Self::Refused(Refusal::Failed(error)) => error.into_response(),
        }
    }
}
