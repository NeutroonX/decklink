use std::sync::Arc;

use axum::{Extension, Router};
use loco_rs::prelude::*;
use tera::{Kwargs, State};

use crate::assets;

/// Tera with the templates in `assets/views/` and the function `asset(path="src/styles/main.css")`.
///
/// Every request gets the templates, and a release build would copy them each time. That is most of
/// a megabyte, so many open requests could fill the memory. Behind an `Arc` they share one.
pub struct ViewEngineInitializer;

#[async_trait]
impl Initializer for ViewEngineInitializer {
    fn name(&self) -> String {
        "view-engine".to_string()
    }

    async fn after_routes(&self, router: Router, _ctx: &AppContext) -> Result<Router> {
        let views = TeraView::build_with_post_process(|tera| {
            tera.register_function("asset", |arguments: Kwargs, _: &State<'_>| {
                arguments.must_get::<&str>("path").map(assets::url)
            });
            Ok(())
        })?;
        Ok(router.layer(Extension(ViewEngine::from(Arc::new(views)))))
    }
}
