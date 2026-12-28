use std::sync::Arc;

use axum::{
    extract::FromRequestParts,
    http::{HeaderValue, header::CACHE_CONTROL, request::Parts},
};
use loco_rs::prelude::*;
use serde::Serialize;

use super::preferences::Preferences;
use crate::{
    deck::art,
    models::owners,
    views::layout::{Layout, Page},
};

/// What every page needs besides its own content: whose page it is, where it is, the visitor's view
/// and theme, and the templates.
pub struct Frame {
    pub owner: owners::Model,
    pub preferences: Preferences,
    /// The address of the site, without a slash at the end.
    host: String,
    path: String,
    templates: Arc<TeraView>,
}

impl FromRequestParts<AppContext> for Frame {
    type Rejection = Error;

    async fn from_request_parts(parts: &mut Parts, ctx: &AppContext) -> Result<Self> {
        let ViewEngine(templates) = ViewEngine::from_request_parts(parts, ctx).await?;
        Ok(Self {
            owner: owners::Model::the_owner(&ctx.db).await?,
            preferences: Preferences::of(parts),
            host: ctx.config.server.host.trim_end_matches('/').to_string(),
            path: parts.uri.path().to_string(),
            templates,
        })
    }
}

impl Frame {
    /// The page gives the address of the deck instead of its own.
    #[must_use]
    pub fn at_home(self) -> Self {
        Self {
            path: "/".to_string(),
            ..self
        }
    }

    /// The title of a page other than the deck itself.
    pub fn title(&self, page: &str) -> String {
        format!("{page} - {}", self.owner.handle)
    }

    pub fn show(&self, template: &str, title: &str, content: impl Serialize) -> Result<Response> {
        let page = Layout {
            page: Page {
                title,
                description: &self.owner.tagline,
                url: &format!("{}{}", self.host, self.path),
            },
            theme: self.preferences.theme(),
            view: self.preferences.view(),
            art: art(),
            content,
        };
        let caching = (CACHE_CONTROL, HeaderValue::from_static("private, no-cache"));
        let html = format::view(&*self.templates, template, page)?;
        Ok((self.preferences.cookies(), [caching], html).into_response())
    }
}
