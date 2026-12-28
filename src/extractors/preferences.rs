use axum::{
    http::{HeaderName, header::SET_COOKIE, request::Parts},
    response::AppendHeaders,
};
use loco_rs::prelude::cookie::CookieJar;
use url::form_urlencoded;

/// A choice between two values. The query parameter and the cookie have the same name, and the
/// first value is the default.
struct Setting {
    name: &'static str,
    values: [&'static str; 2],
}

const VIEW: Setting = Setting {
    name: "view",
    values: ["list", "grid"],
};

const THEME: Setting = Setting {
    name: "theme",
    values: ["white", "black"],
};

const ONE_YEAR: u32 = 365 * 24 * 60 * 60;

/// How the visitor likes to see the deck.
#[derive(Clone, Copy, Debug)]
pub struct Preferences {
    view: Choice,
    theme: Choice,
}

#[derive(Clone, Copy, Debug)]
struct Choice {
    name: &'static str,
    value: &'static str,
    /// Asked for in the address of this page.
    is_new: bool,
}

impl Preferences {
    pub fn of(parts: &Parts) -> Self {
        let query = parts.uri.query().unwrap_or_default();
        let cookies = CookieJar::from_headers(&parts.headers);
        Self {
            view: VIEW.chosen(query, &cookies),
            theme: THEME.chosen(query, &cookies),
        }
    }

    pub fn view(&self) -> &'static str {
        self.view.value
    }

    pub fn theme(&self) -> &'static str {
        self.theme.value
    }

    /// True when the visitor came to switch the view or the theme.
    pub fn is_switched(&self) -> bool {
        self.view.is_new || self.theme.is_new
    }

    /// Stores what was just asked for. The console's script writes the same cookies, so they are
    /// open to scripts.
    pub fn cookies(&self) -> AppendHeaders<Vec<(HeaderName, String)>> {
        let new = [self.view, self.theme]
            .into_iter()
            .filter(|choice| choice.is_new)
            .map(|Choice { name, value, .. }| {
                let cookie = format!("{name}={value}; Path=/; Max-Age={ONE_YEAR}; SameSite=Lax");
                (SET_COOKIE, cookie)
            });
        AppendHeaders(new.collect())
    }
}

impl Setting {
    /// The value in the address, or else in the cookie, or else the default. Values that do not
    /// exist are passed over.
    fn chosen(&self, query: &str, cookies: &CookieJar) -> Choice {
        let asked = form_urlencoded::parse(query.as_bytes())
            .filter(|(name, _)| name == self.name)
            .find_map(|(_, value)| self.known(&value));
        let kept = cookies
            .get(self.name)
            .and_then(|cookie| self.known(cookie.value()));
        Choice {
            name: self.name,
            value: asked.or(kept).unwrap_or(self.values[0]),
            is_new: asked.is_some(),
        }
    }

    fn known(&self, value: &str) -> Option<&'static str> {
        self.values.into_iter().find(|known| *known == value)
    }
}

#[cfg(test)]
mod tests {
    use axum::http::{Request, header::COOKIE};

    use super::Preferences;

    /// View and theme of a visitor who opens `address`.
    fn preferences(address: &str, cookies: &str) -> Preferences {
        let request = Request::builder().uri(address).header(COOKIE, cookies);
        let (parts, ()) = request.body(()).unwrap().into_parts();
        Preferences::of(&parts)
    }

    fn seen(address: &str, cookies: &str) -> (&'static str, &'static str) {
        let preferences = preferences(address, cookies);
        (preferences.view(), preferences.theme())
    }

    #[test]
    fn a_new_visitor_sees_a_white_list() {
        assert_eq!(seen("/", ""), ("list", "white"));
    }

    #[test]
    fn the_cookies_are_remembered() {
        assert_eq!(seen("/", "view=grid; theme=black"), ("grid", "black"));
    }

    #[test]
    fn the_address_comes_before_the_cookies() {
        assert_eq!(
            seen("/?view=list&theme=white", "view=grid; theme=black"),
            ("list", "white")
        );
    }

    #[test]
    fn values_that_do_not_exist_are_passed_over() {
        assert_eq!(
            seen("/?view=table", "view=grid; theme=red"),
            ("grid", "white")
        );
        assert!(!preferences("/?view=table&theme=", "").is_switched());
    }

    #[test]
    fn only_what_the_address_asks_for_is_stored() {
        let preferences = preferences("/?theme=black", "view=grid");
        assert!(preferences.is_switched());
        let cookies: Vec<_> = preferences
            .cookies()
            .0
            .into_iter()
            .map(|(_, cookie)| cookie)
            .collect();
        assert_eq!(
            cookies,
            ["theme=black; Path=/; Max-Age=31536000; SameSite=Lax"]
        );
    }
}
