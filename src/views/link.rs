use serde::Serialize;

use crate::{deck::art, models::links};

/// A link as the API and the console know it.
#[derive(Debug, Serialize)]
pub struct Link {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub url: String,
    pub label: String,
    pub symbol: &'static str,
    pub size: String,
    pub hidden: bool,
    pub clicks: i64,
}

impl From<links::Model> for Link {
    fn from(link: links::Model) -> Self {
        Self {
            id: link.id,
            name: link.name,
            slug: link.slug,
            url: link.url,
            label: link.label,
            symbol: art().symbols.known_name(&link.symbol),
            size: link.size,
            hidden: link.hidden,
            clicks: link.clicks,
        }
    }
}
