//! The public page, and the redirects behind its cards.

use axum::{
    http::{
        HeaderMap, HeaderValue, Method, StatusCode,
        header::{HeaderName, LOCATION},
    },
    middleware::map_response,
};
use loco_rs::{controller::Routes, prelude::*};

use crate::{
    caching,
    extractors::{frame::Frame, link::VisibleLink},
    models::links,
    views::deck::{DeckPage, slots},
};

pub fn routes() -> Routes {
    let go = get(go)
        .layer(map_response(unlisted))
        .layer(map_response(caching::never));
    Routes::new()
        .add("/", get(home))
        .add("/go/{slug}", go)
        .add("/robots.txt", get(robots))
}

#[debug_handler]
async fn home(State(ctx): State<AppContext>, frame: Frame) -> Result<Response> {
    let links = links::Model::visible(&ctx.db).await?;
    let content = DeckPage {
        owner: (&frame.owner).into(),
        intro: (&frame.owner).into(),
        hero: frame.owner.hero.0.iter().map(Into::into).collect(),
        slots: slots(&links),
        opening: !frame.preferences.is_switched(),
    };
    frame.show("deck.html", &frame.owner.handle, content)
}

#[debug_handler]
async fn go(
    VisibleLink(link): VisibleLink,
    State(ctx): State<AppContext>,
    method: Method,
    headers: HeaderMap,
) -> Response {
    if is_visit(&method, &headers)
        && let Err(error) = link.count_click(&ctx.db).await
    {
        // The visitor should arrive all the same.
        tracing::error!(%error, link = link.slug, "a click was not counted");
    }
    (StatusCode::FOUND, [(LOCATION, link.url)]).into_response()
}

/// Browsers and link checkers also ask without anybody clicking. Browsers say so in one of these
/// headers, depending on their age.
fn is_visit(method: &Method, headers: &HeaderMap) -> bool {
    let is_early = ["sec-purpose", "purpose", "x-purpose", "x-moz"]
        .into_iter()
        .filter_map(|name| headers.get(name)?.to_str().ok())
        .any(|purpose| purpose.contains("prefetch") || purpose.contains("preview"));
    method == Method::GET && !is_early
}

/// Keeps the redirects out of search results. The pages they lead to have their own entries.
async fn unlisted(mut response: Response) -> Response {
    response.headers_mut().insert(
        HeaderName::from_static("x-robots-tag"),
        HeaderValue::from_static("noindex"),
    );
    response
}

#[debug_handler]
async fn robots() -> &'static str {
    "User-agent: *\nDisallow: /go/\nDisallow: /console\n"
}
