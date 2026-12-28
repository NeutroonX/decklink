use serde::Serialize;

use crate::deck::Art;

/// What `layout.html` needs on every page, next to the content of the page itself.
#[derive(Serialize)]
pub struct Layout<'a, T> {
    pub page: Page<'a>,
    /// How the owner shows the deck, and in which colours.
    pub view: &'a str,
    pub theme: &'a str,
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
