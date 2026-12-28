use axum::http::StatusCode;
use decklink::models::hero::Hero;
use serde_json::{Value, json};

use crate::support::Site;

const LINKS: &str = "/console/api/links";

fn address(id: i64) -> String {
    format!("{LINKS}/{id}")
}

#[tokio::test]
async fn a_new_link_is_answered_as_it_was_stored() {
    let site = Site::open_as_owner().await;
    let answer = site
        .browser
        .post(LINKS)
        .json(&json!({
            "name": " Instagram ",
            "url": "instagram.com/you",
            "label": "Photos",
            "symbol": "camera",
        }))
        .await;
    answer.assert_status(StatusCode::CREATED);
    let id = site.deck().await[0].id;
    assert_eq!(
        answer.json::<Value>(),
        json!({
            "id": id,
            "name": "Instagram",
            "slug": "instagram",
            "url": "https://instagram.com/you",
            "label": "Photos",
            "symbol": "camera",
            "size": "small",
            "hidden": false,
            "clicks": 0,
        })
    );
}

#[tokio::test]
async fn every_broken_rule_gets_its_message() {
    let site = Site::open_as_owner().await;
    let answer = site
        .browser
        .post(LINKS)
        .json(&json!({"label": "Photos and a lot of words"}))
        .await;
    answer.assert_status_unprocessable_entity();
    assert_eq!(
        answer.json::<Value>(),
        json!({"errors": {
            "name": "Give the link a name.",
            "url": "Use a web address, like https://example.com.",
            "label": "Keep the small text to 24 characters.",
            "symbol": "Pick one of the symbols.",
        }})
    );
    assert_eq!(site.names().await, [""; 0]);
}

#[tokio::test]
async fn a_change_leaves_the_other_fields_alone() {
    let site = Site::open_as_owner().await;
    let link = site.add("Reddit").await;
    let changes = json!({"name": "Threads", "size": "wide", "hidden": true});
    let answer = site.browser.patch(&address(link.id)).json(&changes).await;
    answer.assert_status_ok();
    assert_eq!(
        answer.json::<Value>(),
        json!({
            "id": link.id,
            "name": "Threads",
            "slug": "reddit",
            "url": "https://www.reddit.com/user/you",
            "label": "Threads",
            "symbol": "robot",
            "size": "wide",
            "hidden": true,
            "clicks": 0,
        })
    );
}

#[tokio::test]
async fn a_change_keeps_the_rules() {
    let site = Site::open_as_owner().await;
    let link = site.add("Reddit").await;
    for (field, value, message) in [
        ("name", "", "Give the link a name."),
        ("symbol", "key", "Pick one of the symbols."),
        ("size", "huge", "Pick small, wide or full."),
        (
            "url",
            "javascript:alert(1)",
            "Use a web address, like https://example.com.",
        ),
    ] {
        let changes = json!({field: value});
        let answer = site.browser.patch(&address(link.id)).json(&changes).await;
        answer.assert_status_unprocessable_entity();
        assert_eq!(answer.json::<Value>(), json!({"errors": {field: message}}));
    }
    assert_eq!(site.deck().await, [link]);
}

#[tokio::test]
async fn a_link_can_be_removed_once() {
    let site = Site::open_as_owner().await;
    let link = site.add("Reddit").await;
    site.add("Books").await;
    let answer = site.browser.delete(&address(link.id)).await;
    answer.assert_status(StatusCode::NO_CONTENT);
    assert_eq!(site.names().await, ["Books"]);
    let again = site.browser.delete(&address(link.id)).await;
    again.assert_status_not_found();
}

#[tokio::test]
async fn an_unknown_id_is_not_found() {
    let site = Site::open_as_owner().await;
    for address in [address(7), format!("{LINKS}/seven")] {
        for answer in [
            site.browser.patch(&address).json(&json!({})).await,
            site.browser.delete(&address).await,
        ] {
            answer.assert_status_not_found();
            assert_eq!(answer.json::<Value>(), json!({"error": "not_found"}));
        }
    }
}

#[tokio::test]
async fn the_deck_can_be_put_in_another_order() {
    let site = Site::open_as_owner().await;
    let reddit = site.add("Reddit").await.id;
    let books = site.add("Books").await.id;
    let order = json!({"ids": [books, reddit]});
    let answer = site
        .browser
        .put("/console/api/links/order")
        .json(&order)
        .await;
    answer.assert_status(StatusCode::NO_CONTENT);
    assert_eq!(site.names().await, ["Books", "Reddit"]);
}

#[tokio::test]
async fn the_order_of_another_deck_is_a_conflict() {
    let site = Site::open_as_owner().await;
    let reddit = site.add("Reddit").await.id;
    site.add("Books").await;
    let order = json!({"ids": [reddit]});
    let answer = site
        .browser
        .put("/console/api/links/order")
        .json(&order)
        .await;
    answer.assert_status_conflict();
    assert_eq!(answer.json::<Value>(), json!({"error": "conflict"}));
    assert_eq!(site.names().await, ["Reddit", "Books"]);
}

/// `422` always comes with a message for each field, so these are something else.
#[tokio::test]
async fn a_body_nobody_can_read_is_a_bad_request() {
    let site = Site::open_as_owner().await;
    for body in ["", "{", r#"{"name":7}"#] {
        let request = site.browser.post(LINKS).text(body);
        let answer = request.content_type("application/json").await;
        answer.assert_status_bad_request();
        assert_eq!(answer.json::<Value>(), json!({"error": "bad_request"}));
    }
}

#[tokio::test]
async fn a_body_has_at_most_64_kilobytes() {
    let site = Site::open_as_owner().await;
    let link = json!({"name": "a".repeat(64 * 1024)});
    let answer = site.browser.post(LINKS).json(&link).await;
    answer.assert_status_payload_too_large();
}

#[tokio::test]
async fn the_owner_decides_how_visitors_see_the_deck() {
    let site = Site::open_as_owner().await;
    let show = async |view| {
        let view = json!({ "view": view });
        site.browser.put("/console/api/view").json(&view).await
    };
    show("grid").await.assert_status(StatusCode::NO_CONTENT);
    assert_eq!(site.owner().await.view, "grid");

    let refused = show("tree").await;
    refused.assert_status_unprocessable_entity();
    assert_eq!(
        refused.json::<Value>(),
        json!({"errors": {"view": "The view is list or grid."}})
    );
    assert_eq!(site.owner().await.view, "grid");
}

#[tokio::test]
async fn the_page_is_changed_in_one_go() {
    let site = Site::open_as_owner().await;
    let card = |title| {
        json!({
            "label": "LATEST POST",
            "title": title,
            "text": " Short ",
            "url": "example.substack.com/p/one",
            "action": "Open on Substack",
            "symbol": "substack",
        })
    };
    let changes = json!({"badge": "//Vee", "hero": [card("One"), card("Two")]});
    let answer = site.browser.patch("/console/api/page").json(&changes).await;
    answer.assert_status(StatusCode::NO_CONTENT);

    let owner = site.owner().await;
    assert_eq!(owner.badge, "//Vee");
    assert_eq!(owner.tagline, "My photos, my threads, my bookshelf.");
    assert_eq!(owner.hero.0.len(), 2);
    assert_eq!(owner.hero.0[1].title, "Two");
    assert_eq!(owner.hero.0[0].text, "Short");
    assert_eq!(owner.hero.0[0].url, "https://example.substack.com/p/one");
}

#[tokio::test]
async fn a_problem_on_the_page_names_the_card_and_the_field_and_nothing_is_stored() {
    let site = Site::open_as_owner().await;
    let send = async |changes: Value| {
        let answer = site.browser.patch("/console/api/page").json(&changes).await;
        answer.assert_status_unprocessable_entity();
        answer.json::<Value>()
    };
    let good = json!({"title": "One", "url": "example.com", "symbol": "pen"});
    let bad = json!({"label": "caf\u{e9}", "url": "javascript:alert(1)", "symbol": "key"});
    assert_eq!(
        send(json!({"handle": "", "note": "New", "theme": "red", "hero": [good, bad]})).await,
        json!({"errors": {
            "handle": "The handle cannot be empty.",
            "hero.1.label": "The label can only have plain letters, digits and signs.",
            "hero.1.title": "Give the card a title.",
            "hero.1.url": "Use a web address, like https://example.com.",
            "hero.1.symbol": "Pick one of the symbols.",
            "theme": "The theme is white or black.",
        }})
    );
    assert_eq!(
        send(json!({"hero": vec![good; 9]})).await,
        json!({"errors": {"hero": "Keep it to 8 hero cards."}})
    );
    let owner = site.owner().await;
    assert_eq!(owner.note, "");
    assert_eq!(owner.hero, Hero::default());
}
