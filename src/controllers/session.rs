//! Logging in and out.

use axum::{
    http::{StatusCode, header::RETRY_AFTER},
    middleware::map_response,
};
use loco_rs::{controller::Routes, prelude::*};
use serde::Deserialize;

use crate::{
    caching,
    extractors::{frame::Frame, visitor::Visitor},
    login_guard::{LoginGuard, Verdict},
    models::{links, owners},
    views::deck::{LoginPage, stack},
};

const NO_PASSWORD: &str = "Set a password on the server first: decklink task owner:password";

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/console")
        .add("/login", get(show).post(log_in))
        .add("/logout", post(log_out))
        .layer(map_response(caching::never))
}

#[debug_handler]
async fn show(
    MaybeCurrentUser(owner): MaybeCurrentUser<owners::Model>,
    State(ctx): State<AppContext>,
    frame: Frame,
) -> Result<Response> {
    if owner.is_some() {
        return format::redirect("/console");
    }
    let has_password = frame.owner.password_hash.is_some();
    login_page(&ctx, &frame, (!has_password).then_some(NO_PASSWORD)).await
}

#[derive(Deserialize)]
struct Login {
    #[serde(default)]
    password: String,
}

#[debug_handler]
async fn log_in(
    State(ctx): State<AppContext>,
    SharedStore(guard): SharedStore<LoginGuard>,
    Visitor(visitor): Visitor,
    session: Session,
    frame: Frame,
    Form(login): Form<Login>,
) -> Result<Response> {
    let Some(password_hash) = frame.owner.password_hash.clone() else {
        let page = login_page(&ctx, &frame, Some(NO_PASSWORD)).await?;
        return Ok((StatusCode::UNAUTHORIZED, page).into_response());
    };
    match guard.check(visitor, login.password, password_hash).await? {
        Verdict::Right => {
            let session = session.renew().set_user_id(&frame.owner.session_key);
            Ok((session, format::redirect("/console")?).into_response())
        }
        Verdict::Wrong => {
            let page = login_page(&ctx, &frame, Some("That password is wrong.")).await?;
            Ok((StatusCode::UNAUTHORIZED, page).into_response())
        }
        Verdict::Closed { wait } => {
            // The last moment before it opens is still a wait.
            let seconds = wait.as_secs().max(1);
            let minutes = seconds.div_ceil(60);
            let error = format!("Too many wrong passwords. Try again in {minutes} min.");
            let page = login_page(&ctx, &frame, Some(&error)).await?;
            let retry = [(RETRY_AFTER, seconds.to_string())];
            Ok((StatusCode::TOO_MANY_REQUESTS, retry, page).into_response())
        }
    }
}

#[debug_handler(state = AppContext)]
async fn log_out(session: Session) -> Result<Response> {
    Ok((session.clear(), format::redirect("/")?).into_response())
}

async fn login_page(ctx: &AppContext, frame: &Frame, error: Option<&str>) -> Result<Response> {
    let links = links::Model::visible(&ctx.db).await?;
    let content = LoginPage {
        error,
        stack: stack(&links),
    };
    frame.show("login.html", &frame.title("Log in"), content)
}
