use axum::{
    http::{StatusCode, request::Parts},
    response::Redirect,
};
use loco_rs::prelude::*;

use crate::{controllers::api, models::owners};

/// The owner, signed in. A stranger is sent to the login page, and the API answers them `401`.
pub type SignedIn = CurrentUser<owners::Model>;

#[async_trait]
impl SessionUser for owners::Model {
    /// A session carries the owner's session key, which every new password replaces.
    async fn find_by_session_id(ctx: &AppContext, key: &str) -> Result<Option<Self>> {
        Ok(Self::find_by_session_key(&ctx.db, key).await?)
    }

    async fn on_signed_out(_ctx: &AppContext, parts: &Parts) -> Response {
        if api::answers(parts.uri.path()) {
            let body = axum::Json(data!({"error": "signed_out"}));
            (StatusCode::UNAUTHORIZED, body).into_response()
        } else {
            Redirect::to("/console/login").into_response()
        }
    }
}
