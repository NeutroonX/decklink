//! The public page, the count of its visits, and the redirects behind its cards.

use axum::{
    http::{
        HeaderMap, HeaderValue, Method, StatusCode,
        header::{HeaderName, LOCATION, USER_AGENT},
    },
    middleware::map_response,
};
use loco_rs::{controller::Routes, prelude::*};
use sea_orm::prelude::ChronoUtc;

use crate::{
    caching,
    extractors::{browser::Browser, frame::Frame, link::VisibleLink},
    models::{links, owners, visits},
    views::deck::{DeckPage, slots},
};

pub fn routes() -> Routes {
    let go = get(go)
        .layer(map_response(unlisted))
        .layer(map_response(caching::never));
    Routes::new()
        .add("/", get(home))
        .add("/visit", post(visit).layer(map_response(caching::never)))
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
    };
    frame.show("deck.html", &frame.owner.handle, content)
}

/// The script of the page calls this, so whoever only fetches the page is not counted. That is most
/// programs. The owner is no visitor either.
#[debug_handler]
async fn visit(
    MaybeCurrentUser(owner): MaybeCurrentUser<owners::Model>,
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    browser: Browser,
) -> Result<Response> {
    if owner.is_some() || is_program(&headers) {
        return Ok(StatusCode::NO_CONTENT.into_response());
    }
    visits::Model::record(&ctx.db, &browser.id, ChronoUtc::now().timestamp()).await?;
    Ok((browser, StatusCode::NO_CONTENT).into_response())
}

/// Some search engines run scripts too, but they say who they are.
fn is_program(headers: &HeaderMap) -> bool {
    let name = headers.get(USER_AGENT).and_then(|name| name.to_str().ok());
    let name = name.unwrap_or_default().to_lowercase();
    ["bot", "crawl", "spider"]
        .iter()
        .any(|word| name.contains(word))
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
    "User-agent: *\nDisallow: /go/\nDisallow: /visit\nDisallow: /console\n"
}
