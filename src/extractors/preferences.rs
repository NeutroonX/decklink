use axum::{
    http::{HeaderName, header::SET_COOKIE, request::Parts},
    response::AppendHeaders,
};
use loco_rs::prelude::cookie::CookieJar;
use url::form_urlencoded;

/// The query parameter and the cookie have the same name.
const NAME: &str = "theme";

/// The first one is the default.
const THEMES: [&str; 2] = ["white", "black"];

const ONE_YEAR: u32 = 365 * 24 * 60 * 60;

/// What the visitor chooses. How the deck is shown is up to its owner.
#[derive(Clone, Copy, Debug)]
pub struct Preferences {
    theme: &'static str,
    /// The theme was asked for in the address of this page.
    is_new: bool,
}

impl Preferences {
    /// The theme in the address, or else in the cookie, or else the default. Values that do not
    /// exist are passed over.
    pub fn of(parts: &Parts) -> Self {
        let query = parts.uri.query().unwrap_or_default();
        let asked = form_urlencoded::parse(query.as_bytes())
            .filter(|(name, _)| name == NAME)
            .find_map(|(_, value)| known(&value));
        let kept = CookieJar::from_headers(&parts.headers)
            .get(NAME)
            .and_then(|cookie| known(cookie.value()));
        Self {
            theme: asked.or(kept).unwrap_or(THEMES[0]),
            is_new: asked.is_some(),
        }
    }

    pub fn theme(&self) -> &'static str {
        self.theme
    }

    /// True when the visitor came to switch the theme.
    pub fn is_switched(&self) -> bool {
        self.is_new
    }

    /// Stores what was just asked for. The console's script writes the same cookie, so it is open
    /// to scripts.
    pub fn cookies(&self) -> AppendHeaders<Option<(HeaderName, String)>> {
        let cookie = format!(
            "{NAME}={}; Path=/; Max-Age={ONE_YEAR}; SameSite=Lax",
            self.theme
        );
        AppendHeaders(self.is_new.then_some((SET_COOKIE, cookie)))
    }
}

fn known(value: &str) -> Option<&'static str> {
    THEMES.into_iter().find(|known| *known == value)
}

#[cfg(test)]
mod tests {
    use axum::http::{Request, header::COOKIE};

    use super::Preferences;

    /// What a visitor who opens `address` prefers.
    fn preferences(address: &str, cookies: &str) -> Preferences {
        let request = Request::builder().uri(address).header(COOKIE, cookies);
        let (parts, ()) = request.body(()).unwrap().into_parts();
        Preferences::of(&parts)
    }

    #[test]
    fn a_new_visitor_sees_white() {
        assert_eq!(preferences("/", "").theme(), "white");
    }

    #[test]
    fn the_cookie_is_remembered() {
        let preferences = preferences("/", "theme=black");
        assert_eq!(preferences.theme(), "black");
        assert!(preferences.cookies().0.is_none());
    }

    #[test]
    fn the_address_comes_before_the_cookie() {
        assert_eq!(preferences("/?theme=white", "theme=black").theme(), "white");
    }

    #[test]
    fn values_that_do_not_exist_are_passed_over() {
        assert_eq!(preferences("/?theme=red", "theme=black").theme(), "black");
        assert_eq!(preferences("/", "theme=red").theme(), "white");
        assert!(!preferences("/?theme=", "").is_switched());
    }

    #[test]
    fn what_the_address_asks_for_is_stored() {
        let preferences = preferences("/?theme=black", "");
        assert!(preferences.is_switched());
        let (_, cookie) = preferences.cookies().0.unwrap();
        assert_eq!(
            cookie,
            "theme=black; Path=/; Max-Age=31536000; SameSite=Lax"
        );
    }
}
