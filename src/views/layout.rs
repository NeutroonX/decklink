use serde::Serialize;

use crate::deck::Art;

/// What `layout.html` needs on every page, next to the content of the page itself.
#[derive(Serialize)]
pub struct Layout<'a, T> {
    pub page: Page<'a>,
    pub theme: &'static str,
    /// How the owner shows the deck.
    pub view: &'a str,
    pub art: &'static Art,
    #[serde(flatten)]
    pub content: T,
}

#[derive(Serialize)]
pub struct Page<'a> {
    pub title: &'a str,
    pub description: &'a str,
    pub url: &'a str,
}
