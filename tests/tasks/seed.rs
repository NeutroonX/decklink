use decklink::{app::App, models::links::Model};
use loco_rs::testing::prelude::seed;

use crate::support::{Site, new_link};

#[tokio::test]
async fn an_empty_deck_gets_three_examples() {
    let site = Site::open().await;
    seed::<App>(&site.ctx).await.unwrap();
    let deck = site.deck().await;
    let examples: Vec<_> = deck
        .iter()
        .map(|link| [&link.name, &link.symbol, &link.label, &link.url].map(String::as_str))
        .collect();
    assert_eq!(
        examples,
        [
            [
                "Instagram",
                "camera",
                "Photos",
                "https://www.instagram.com/"
            ],
            ["Reddit", "robot", "Threads", "https://www.reddit.com/"],
            ["Goodreads", "book", "Books", "https://www.goodreads.com/"],
        ]
    );
}

#[tokio::test]
async fn a_second_time_adds_nothing() {
    let site = Site::open().await;
    seed::<App>(&site.ctx).await.unwrap();
    let deck = site.deck().await;
    seed::<App>(&site.ctx).await.unwrap();
    assert_eq!(site.deck().await, deck);
}

#[tokio::test]
async fn the_owners_own_links_stay_alone() {
    let site = Site::open().await;
    Model::add(&site.ctx.db, new_link("My films"))
        .await
        .unwrap();
    seed::<App>(&site.ctx).await.unwrap();
    assert_eq!(site.names().await, ["My films"]);
}
