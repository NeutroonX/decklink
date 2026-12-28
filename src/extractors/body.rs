use axum::{
    extract::{FromRequest, Request, rejection::JsonRejection},
    http::StatusCode,
};
use loco_rs::prelude::*;
use serde::de::DeserializeOwned;

use crate::controllers::api::Problem;

/// A JSON body. One that cannot be read is answered in JSON too, like every problem of the API.
pub struct Body<T>(pub T);

impl<T: DeserializeOwned> FromRequest<AppContext> for Body<T> {
    type Rejection = Problem;

    async fn from_request(request: Request, ctx: &AppContext) -> Result<Self, Problem> {
        match axum::Json::from_request(request, ctx).await {
            Ok(axum::Json(body)) => Ok(Self(body)),
            // Axum says 422 here. In this API that status always comes with a message per field.
            Err(JsonRejection::JsonDataError(_)) => {
                Err(Problem::Unreadable(StatusCode::BAD_REQUEST))
            }
            Err(rejection) => Err(Problem::Unreadable(rejection.status())),
        }
    }
}
