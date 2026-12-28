use axum::{extract::FromRequestParts, http::request::Parts};
use loco_rs::prelude::*;

use crate::{controllers::not_found, models::links};

/// The link whose id is in the path. A text that is no number names no link either.
pub struct AnyLink(pub links::Model);

/// The link whose slug is in the path, unless it is hidden.
pub struct VisibleLink(pub links::Model);

impl FromRequestParts<AppContext> for AnyLink {
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, ctx: &AppContext) -> Result<Self, Response> {
        let link = match Path::from_request_parts(parts, ctx).await {
            Ok(Path(id)) => links::Model::find_by_id(&ctx.db, id).await,
            Err(_) => Ok(None),
        };
        found(link, parts, ctx).await.map(Self)
    }
}

impl FromRequestParts<AppContext> for VisibleLink {
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, ctx: &AppContext) -> Result<Self, Response> {
        let link = match Path::<String>::from_request_parts(parts, ctx).await {
            Ok(Path(slug)) => links::Model::find_visible(&ctx.db, &slug).await,
            Err(_) => Ok(None),
        };
        found(link, parts, ctx).await.map(Self)
    }
}

async fn found(
    link: Result<Option<links::Model>, DbErr>,
    parts: &mut Parts,
    ctx: &AppContext,
) -> Result<links::Model, Response> {
    match link {
        Ok(Some(link)) => Ok(link),
        Ok(None) => Err(not_found::respond(parts, ctx).await),
        Err(error) => Err(Error::from(error).into_response()),
    }
}
