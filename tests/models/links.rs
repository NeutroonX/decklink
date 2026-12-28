use decklink::models::{
    links::{LinkChanges, Model, NewLink},
    refusal::Refusal,
};

use crate::support::{Site, at_once, new_link};

fn renamed(name: &str) -> LinkChanges {
    LinkChanges {
        name: Some(name.to_string()),
        ..LinkChanges::default()
    }
}

#[tokio::test]
async fn a_new_card_goes_to_the_end_of_the_deck() {
    let site = Site::open().await;
    site.add("Reddit").await;
    let card = site.add("Books").await;
    assert_eq!(site.names().await, ["Reddit", "Books"]);
    assert_eq!(
        (card.size.as_str(), card.hidden, card.clicks),
        ("small", false, 0)
    );
}

#[tokio::test]
async fn cards_with_the_same_name_get_different_slugs() {
    let site = Site::open().await;
    let mut slugs = Vec::new();
    for name in ["Reddit", "reddit!", "REDDIT", "写真", "本"] {
        slugs.push(site.add(name).await.slug);
    }
    assert_eq!(slugs, ["reddit", "reddit-2", "reddit-3", "link", "link-2"]);
}

#[tokio::test]
async fn a_slug_stays_when_the_name_changes() {
    let site = Site::open().await;
    let card = site.add("Reddit").await;
    let card = card
        .change(&site.ctx.db, &renamed("Threads"))
        .await
        .unwrap();
    assert_eq!(
        (card.name.as_str(), card.slug.as_str()),
        ("Threads", "reddit")
    );
}

#[tokio::test]
async fn one_broken_rule_keeps_everything_as_it_was() {
    let site = Site::open().await;
    let nameless = NewLink {
        name: String::new(),
        ..new_link("")
    };
    let refused = Model::add(&site.ctx.db, nameless).await;
    assert!(matches!(refused, Err(Refusal::Invalid(_))));
    assert_eq!(site.names().await, [""; 0]);

    let card = site.add("Reddit").await;
    let changes = LinkChanges {
        size: Some("huge".to_string()),
        ..renamed("Threads")
    };
    let refused = card.clone().change(&site.ctx.db, &changes).await;
    assert!(matches!(refused, Err(Refusal::Invalid(_))));
    assert_eq!(site.deck().await, [card]);
}

#[tokio::test]
async fn a_removed_card_leaves_no_gap() {
    let site = Site::open().await;
    site.add("Reddit").await;
    let books = site.add("Books").await;
    site.add("Films").await;
    books.remove(&site.ctx.db).await.unwrap();
    assert_eq!(site.names().await, ["Reddit", "Films"]);
}

/// Each request has read its card before the other one changes the deck.
#[tokio::test]
async fn cards_removed_at_the_same_time_leave_no_gap() {
    let site = Site::open().await;
    let reddit = site.add("Reddit").await;
    let books = site.add("Books").await;
    site.add("Films").await;
    reddit.remove(&site.ctx.db).await.unwrap();
    books.remove(&site.ctx.db).await.unwrap();
    assert_eq!(site.names().await, ["Films"]);
}

#[tokio::test]
async fn a_card_that_was_removed_meanwhile_is_gone() {
    let site = Site::open().await;
    let card = site.add("Reddit").await;
    site.add("Books").await;
    card.clone().remove(&site.ctx.db).await.unwrap();

    let changed = card.clone().change(&site.ctx.db, &renamed("Threads")).await;
    assert!(matches!(changed, Err(Refusal::Gone)));
    let removed = card.remove(&site.ctx.db).await;
    assert!(matches!(removed, Err(Refusal::Gone)));
    assert_eq!(site.names().await, ["Books"]);
}

/// With one connection the pool already lets them through one by one, so here they get more.
#[tokio::test]
async fn cards_added_at_the_same_time_all_get_a_place() {
    let site = Site::open().await;
    let mut config = site.ctx.config.database.clone();
    config.max_connections = 4;
    let db = loco_rs::db::connect(&config).await.unwrap();

    let requests = (0..12).map(|_| {
        let db = db.clone();
        async move { Model::add(&db, new_link("Reddit")).await.unwrap().slug }
    });
    let mut slugs = at_once(requests).await;
    slugs.sort_unstable();
    slugs.dedup();
    assert_eq!(slugs.len(), 12);
    assert_eq!(site.names().await.len(), 12);
}

#[tokio::test]
async fn the_deck_takes_a_new_order() {
    let site = Site::open().await;
    let reddit = site.add("Reddit").await.id;
    let books = site.add("Books").await.id;
    let films = site.add("Films").await.id;
    Model::reorder(&site.ctx.db, &[films, reddit, books])
        .await
        .unwrap();
    assert_eq!(site.names().await, ["Films", "Reddit", "Books"]);
}

#[tokio::test]
async fn an_order_names_every_card_exactly_once() {
    let site = Site::open().await;
    let reddit = site.add("Reddit").await.id;
    let books = site.add("Books").await.id;
    for ids in [
        vec![],
        vec![books],
        vec![books, books],
        vec![books, reddit, reddit],
        vec![books, reddit, books + 1],
    ] {
        let refused = Model::reorder(&site.ctx.db, &ids).await;
        assert!(matches!(refused, Err(Refusal::OtherDeck)), "{ids:?}");
    }
    assert_eq!(site.names().await, ["Reddit", "Books"]);
}
