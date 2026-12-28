//! The owner's pages.

use axum::middleware::map_response;
use loco_rs::{controller::Routes, prelude::*};

use crate::{
    caching,
    extractors::{frame::Frame, link::AnyLink, owner::SignedIn},
    models::links,
    views::console::ConsolePage,
};

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/console")
        .add("/", get(arrange))
        .add("/page", get(page))
        .add("/links/new", get(add))
        .add("/links/{id}/edit", get(edit))
        .layer(map_response(caching::never))
}

#[debug_handler]
async fn arrange(_: SignedIn, State(ctx): State<AppContext>, frame: Frame) -> Result<Response> {
    let deck = links::Model::deck(&ctx.db).await?;
    let content = ConsolePage::arrange(&frame.owner.view, deck)?;
    frame.show("console.html", &frame.title("Arrange your deck"), content)
}

#[debug_handler(state = AppContext)]
async fn page(_: SignedIn, frame: Frame) -> Result<Response> {
    let content = ConsolePage::page(&frame.owner)?;
    frame.show("console.html", &frame.title("Edit page"), content)
}

#[debug_handler]
async fn add(_: SignedIn, State(ctx): State<AppContext>, frame: Frame) -> Result<Response> {
    let visible = links::Model::visible(&ctx.db).await?;
    let content = ConsolePage::editor(None, &visible)?;
    frame.show("console.html", &frame.title("Add a link"), content)
}

#[debug_handler]
async fn edit(
    _: SignedIn,
    AnyLink(link): AnyLink,
    State(ctx): State<AppContext>,
    frame: Frame,
) -> Result<Response> {
    let title = frame.title(&format!("Edit {}", link.name));
    let visible = links::Model::visible(&ctx.db).await?;
    let content = ConsolePage::editor(Some(link), &visible)?;
    frame.show("console.html", &title, content)
}
