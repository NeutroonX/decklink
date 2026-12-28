//! The answer for an address that leads nowhere.

use axum::{
    extract::{FromRequestParts, Request},
    http::{StatusCode, request::Parts},
};
use loco_rs::prelude::*;

use super::api::{self, Problem};
use crate::{
    caching,
    extractors::frame::Frame,
    models::links,
    views::deck::{NotFoundPage, stack},
};

#[debug_handler]
pub async fn answer(State(ctx): State<AppContext>, request: Request) -> Response {
    let (mut parts, _) = request.into_parts();
    respond(&mut parts, &ctx).await
}

/// JSON from the API, and the "Signal lost" page everywhere else.
pub async fn respond(parts: &mut Parts, ctx: &AppContext) -> Response {
    if api::answers(parts.uri.path()) {
        caching::never(Problem::NotFound.into_response()).await
    } else {
        page(parts, ctx).await.into_response()
    }
}

async fn page(parts: &mut Parts, ctx: &AppContext) -> Result<(StatusCode, Response)> {
    // Whatever the visitor asked for is no address of this site, so it must not be passed on.
    let frame = Frame::from_request_parts(parts, ctx).await?.at_home();
    let links = links::Model::visible(&ctx.db).await?;
    let content = NotFoundPage {
        owner: (&frame.owner).into(),
        stack: stack(&links),
    };
    let page = frame.show("not_found.html", &frame.title("Signal lost"), content)?;
    Ok((StatusCode::NOT_FOUND, page))
}
