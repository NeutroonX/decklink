//! How DECKLINK is put together.

use std::path::Path;

use axum::{Router, middleware::from_fn};
use loco_rs::{
    Result,
    app::{AppContext, Hooks, Initializer},
    bgworker::Queue,
    boot::{BootResult, StartMode, create_app},
    config::Config,
    controller::{
        AppRoutes, Routes,
        middleware::{MiddlewareLayer, default_middleware_stack},
        monitoring,
    },
    db::truncate_table,
    environment::Environment,
    prelude::{async_trait, get},
    task::Tasks,
};
use migration::Migrator;

use crate::{
    caching, controllers, initializers::view_engine::ViewEngineInitializer, models::links, seed,
};

pub struct App;

#[async_trait]
impl Hooks for App {
    fn app_name() -> &'static str {
        env!("CARGO_CRATE_NAME")
    }

    fn app_version() -> String {
        env!("CARGO_PKG_VERSION").to_string()
    }

    async fn boot(
        mode: StartMode,
        environment: &Environment,
        config: Config,
    ) -> Result<BootResult> {
        create_app::<Self, Migrator>(mode, environment, config).await
    }

    async fn before_routes(_ctx: &AppContext) -> Result<Router<AppContext>> {
        Ok(Router::new().fallback(controllers::not_found::answer))
    }

    fn routes(_ctx: &AppContext) -> AppRoutes {
        AppRoutes::empty()
            .add_route(controllers::deck::routes())
            .add_route(Routes::new().add("/_health", get(monitoring::health)))
    }

    fn middlewares(ctx: &AppContext) -> Vec<Box<dyn MiddlewareLayer>> {
        let mut layers = default_middleware_stack(ctx);
        // Loco serves static files outside of its compression. Here they go first, which is
        // innermost, so styles and scripts are compressed too.
        if let Some(files) = layers.iter().position(|layer| layer.name() == "static") {
            layers[..=files].rotate_right(1);
        }
        layers
    }

    async fn initializers(_ctx: &AppContext) -> Result<Vec<Box<dyn Initializer>>> {
        Ok(vec![Box::new(ViewEngineInitializer)])
    }

    async fn after_routes(router: Router, _ctx: &AppContext) -> Result<Router> {
        Ok(router.layer(from_fn(caching::static_files)))
    }

    async fn connect_workers(_ctx: &AppContext, _queue: &Queue) -> Result<()> {
        Ok(())
    }

    fn register_tasks(_tasks: &mut Tasks) {}

    async fn truncate(ctx: &AppContext) -> Result<()> {
        Ok(truncate_table(&ctx.db, links::Entity).await?)
    }

    async fn seed(ctx: &AppContext, _base: &Path) -> Result<()> {
        seed::add_examples(ctx).await
    }
}
