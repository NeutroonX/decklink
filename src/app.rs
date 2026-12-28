//! How DECKLINK is put together.

use std::path::Path;

use axum::{Router, middleware::from_fn};
use loco_rs::{
    Error, Result,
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
    caching, controllers,
    initializers::view_engine::ViewEngineInitializer,
    login_guard::LoginGuard,
    models::links,
    seed,
    tasks::{owner_password::OwnerPassword, owner_profile::OwnerProfile},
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
        Box::pin(create_app::<Self, Migrator>(mode, environment, config)).await
    }

    async fn after_context(ctx: AppContext) -> Result<AppContext> {
        check_session_secret(&ctx.config)?;
        ctx.shared_store.insert(LoginGuard::default());
        Ok(ctx)
    }

    async fn before_routes(_ctx: &AppContext) -> Result<Router<AppContext>> {
        Ok(Router::new().fallback(controllers::not_found::answer))
    }

    fn routes(_ctx: &AppContext) -> AppRoutes {
        AppRoutes::empty()
            .add_route(controllers::deck::routes())
            .add_route(controllers::session::routes())
            .add_route(controllers::console::routes())
            .add_route(controllers::api::routes())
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

    fn register_tasks(tasks: &mut Tasks) {
        tasks.register(OwnerPassword);
        tasks.register(OwnerProfile);
    }

    async fn truncate(ctx: &AppContext) -> Result<()> {
        Ok(truncate_table(&ctx.db, links::Entity).await?)
    }

    async fn seed(ctx: &AppContext, _base: &Path) -> Result<()> {
        seed::add_examples(ctx).await
    }
}

/// Whoever guesses the secret can sign a login of their own, so with a short one nothing starts.
fn check_session_secret(config: &Config) -> Result<()> {
    let session = config.auth.as_ref().and_then(|auth| auth.session.as_ref());
    let secret = session.and_then(|session| session.secret.as_deref());
    if secret.is_some_and(|secret| secret.chars().count() >= 32) {
        Ok(())
    } else {
        Err(Error::string(
            "Set SESSION_SECRET to at least 32 random characters, like the ones from \
             `openssl rand -hex 32`.",
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn start_with(secret: String) -> Result<BootResult> {
        let mut config = App::load_config(&Environment::Test).await?;
        config.database.uri = "sqlite::memory:".to_string();
        let session = config.auth.as_mut().and_then(|auth| auth.session.as_mut());
        session.expect("a session in config/test.yaml").secret = Some(secret);
        App::boot(StartMode::ServerOnly, &Environment::Test, config).await
    }

    #[tokio::test]
    async fn a_short_session_secret_stops_the_start() {
        for secret in [String::new(), "short".to_string(), "a".repeat(31)] {
            let refusal = start_with(secret).await.err().expect("no start");
            assert!(
                refusal.to_string().contains("openssl rand -hex 32"),
                "{refusal}"
            );
        }
    }

    #[tokio::test]
    async fn a_session_secret_of_32_characters_is_enough() {
        assert!(start_with("a".repeat(32)).await.is_ok());
    }
}
