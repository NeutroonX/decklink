//! What the tests share: the running site with a database of its own, and its owner.

use std::net::SocketAddr;

use decklink::{
    app::App,
    models::{
        links::{self, LinkChanges, NewLink},
        owners,
    },
};
use loco_rs::{TestServer, app::AppContext, testing::prelude::*};
use sea_orm::{ActiveModelTrait, ActiveValue::Set, IntoActiveModel};
use tokio::task::{JoinSet, LocalSet};

/// The owner's password, and its hash with as little work as Argon2 allows.
pub const PASSWORD: &str = "correct horse battery";
const PASSWORD_HASH: &str = "$argon2id$v=19$m=8,t=1,p=1$b25seS1mb3ItdGVzdHM\
                             $V15WB2CdFOeTS5ONuQmm22QUKW1HAiR94H3dvuQXtAw";

/// The site while it runs. In the end it takes its database with it.
pub struct Site {
    /// Reaches the site from this machine and keeps its cookies.
    pub browser: TestServer,
    pub ctx: AppContext,
    _boot: BootResultWrapper,
}

impl Site {
    /// For a visitor. The deck is empty and the owner has no password yet.
    pub async fn open() -> Self {
        let boot = boot_test_with_create_db::<App>().await.unwrap();
        let router = boot.router.clone().unwrap();
        let browser = TestServer::new_with_config(
            router.into_make_service_with_connect_info::<SocketAddr>(),
            RequestConfig {
                save_cookies: true,
                default_content_type: None,
                default_scheme: "http".to_string(),
            },
        );
        Self {
            browser: browser.unwrap(),
            ctx: boot.app_context.clone(),
            _boot: boot,
        }
    }

    /// For the owner, who is signed in.
    pub async fn open_as_owner() -> Self {
        let mut site = Self::open().await;
        let key = site.owner().await.session_key;
        sign_in(&mut site.browser, &site.ctx, key).await.unwrap();
        site
    }

    pub async fn owner(&self) -> owners::Model {
        owners::Model::the_owner(&self.ctx.db).await.unwrap()
    }

    /// Lets the owner log in with [`PASSWORD`].
    pub async fn set_password(&self) {
        let mut owner = self.owner().await.into_active_model();
        owner.password_hash = Set(Some(PASSWORD_HASH.to_string()));
        owner.update(&self.ctx.db).await.unwrap();
    }

    pub async fn add(&self, name: &str) -> links::Model {
        links::Model::add(&self.ctx.db, new_link(name))
            .await
            .unwrap()
    }

    pub async fn hide(&self, link: links::Model) -> links::Model {
        let hidden = LinkChanges {
            hidden: Some(true),
            ..LinkChanges::default()
        };
        link.change(&self.ctx.db, &hidden).await.unwrap()
    }

    /// Lets every visitor see the deck this way.
    pub async fn show_as(&self, view: &str) {
        let owner = self.owner().await;
        owner.set_view(&self.ctx.db, view).await.unwrap();
    }

    pub async fn deck(&self) -> Vec<links::Model> {
        links::Model::deck(&self.ctx.db).await.unwrap()
    }

    /// The names in the deck, after a look at the positions, which count from 0 without a gap.
    pub async fn names(&self) -> Vec<String> {
        let deck = self.deck().await;
        assert!((0..).zip(&deck).all(|(place, link)| link.position == place));
        deck.into_iter().map(|link| link.name).collect()
    }
}

/// Sends all requests before it waits for the first answer.
pub async fn at_once<F>(requests: impl IntoIterator<Item = F>) -> Vec<F::Output>
where
    F: Future<Output: 'static> + 'static,
{
    let here = LocalSet::new();
    let mut answers = JoinSet::new();
    for request in requests {
        answers.spawn_local_on(request, &here);
    }
    here.run_until(answers.join_all()).await
}

pub fn new_link(name: &str) -> NewLink {
    NewLink {
        name: name.to_string(),
        url: "https://www.reddit.com/user/you".to_string(),
        label: "Threads".to_string(),
        symbol: "robot".to_string(),
    }
}
