use axum::{http::request::Parts, response::Redirect};
use loco_rs::prelude::*;

use crate::models::owners;

/// The owner, signed in. A stranger is sent to the login page.
pub type SignedIn = CurrentUser<owners::Model>;

#[async_trait]
impl SessionUser for owners::Model {
    /// A session carries the owner's session key, which every new password replaces.
    async fn find_by_session_id(ctx: &AppContext, key: &str) -> Result<Option<Self>> {
        Ok(Self::find_by_session_key(&ctx.db, key).await?)
    }

    async fn on_signed_out(_ctx: &AppContext, _parts: &Parts) -> Response {
        Redirect::to("/console/login").into_response()
    }
}
