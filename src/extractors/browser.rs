use std::convert::Infallible;

use axum::{
    extract::FromRequestParts,
    http::request::Parts,
    response::{IntoResponseParts, ResponseParts},
};
use loco_rs::{auth::cookies::SignedCookies, hash::random_string, prelude::*};

const COOKIE: &str = "decklink_visitor";

/// The only address that gets to see the cookie.
const PATH: &str = "/visit";

/// 400 days, the longest that browsers keep a cookie. Every visit starts them anew.
const KEPT_FOR: u64 = 400 * 24 * 60 * 60;

/// The browser a request comes from, whatever its address on the internet is at the moment.
///
/// It is known by a random text in a cookie, which says nothing about the person. The answer has to
/// carry this back, or the browser is a new one the next time.
pub struct Browser {
    pub id: String,
    cookies: SignedCookies,
}

impl FromRequestParts<AppContext> for Browser {
    type Rejection = Error;

    async fn from_request_parts(parts: &mut Parts, ctx: &AppContext) -> Result<Self> {
        let cookies = SignedCookies::from_request_parts(parts, ctx).await?;
        let id = cookies
            .get(COOKIE)
            .map_or_else(|| random_string(32), |cookie| cookie.value().to_string());
        Ok(Self { id, cookies })
    }
}

impl IntoResponseParts for Browser {
    type Error = Infallible;

    fn into_response_parts(self, response: ResponseParts) -> Result<ResponseParts, Infallible> {
        let options = self.cookies.options().clone();
        let mut cookie = options.with_max_age(Some(KEPT_FOR)).cookie(COOKIE, self.id);
        cookie.set_path(PATH);
        self.cookies.add(cookie).into_response_parts(response)
    }
}
