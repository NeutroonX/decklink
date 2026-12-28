use axum::http::header::CACHE_CONTROL;
use decklink::deck::art;
use sea_orm::{ActiveModelTrait, ActiveValue::Set, IntoActiveModel};
use serde_json::{Value, json};

use crate::support::Site;

/// What a page hands to its Svelte screen.
fn screen_data(page: &str) -> Value {
    let (_, rest) = page.split_once(r#"type="application/json">"#).unwrap();
    let (json, _) = rest.split_once("</script>").unwrap();
    serde_json::from_str(json).unwrap()
}

#[tokio::test]
async fn the_owner_arranges_every_card_also_the_hidden_ones() {
    let site = Site::open_as_owner().await;
    let reddit = site.add("Reddit").await;
    let films = site.add("Films").await;
    site.hide(films.clone()).await;
    let page = site.browser.get("/console").await;
    page.assert_status_ok();
    page.assert_text_contains("<title>Arrange your deck - ");
    page.assert_text_contains(r#"data-screen="arrange""#);
    assert_eq!(
        screen_data(&page.text()),
        json!({
            "view": "list",
            "links": [
                {
                    "id": reddit.id,
                    "name": "Reddit",
                    "slug": "reddit",
                    "url": "https://www.reddit.com/user/you",
                    "label": "Threads",
                    "symbol": "robot",
                    "size": "small",
                    "hidden": false,
                    "clicks": 0,
                },
                {
                    "id": films.id,
                    "name": "Films",
                    "slug": "films",
                    "url": "https://www.reddit.com/user/you",
                    "label": "Threads",
                    "symbol": "robot",
                    "size": "small",
                    "hidden": true,
                    "clicks": 0,
                },
            ],
            "art": art(),
        })
    );
}

#[tokio::test]
async fn a_new_link_starts_empty_above_the_closed_deck() {
    let site = Site::open_as_owner().await;
    site.add("Reddit").await;
    let hidden = site.add("Films").await;
    site.hide(hidden).await;
    let page = site.browser.get("/console/links/new").await;
    page.assert_text_contains(r#"data-screen="editor""#);
    assert_eq!(
        screen_data(&page.text()),
        json!({"link": null, "stack": ["robot"], "art": art()})
    );
}

#[tokio::test]
async fn an_edited_link_is_not_in_the_closed_deck_as_well() {
    let site = Site::open_as_owner().await;
    let link = site.add("Reddit").await;
    let address = format!("/console/links/{}/edit", link.id);
    let page = site.browser.get(&address).await;
    page.assert_text_contains(r#"data-screen="editor""#);
    let data = screen_data(&page.text());
    assert_eq!(data["link"]["id"], link.id);
    assert_eq!(data["stack"], json!([]));
}

/// After going back to an older version, a link may have a symbol that this one does not know.
#[tokio::test]
async fn an_unknown_symbol_is_shown_as_the_first_one() {
    let site = Site::open_as_owner().await;
    let mut link = site.add("Reddit").await.into_active_model();
    link.symbol = Set("rocket".to_string());
    let link = link.update(&site.ctx.db).await.unwrap();
    let page = site.browser.get("/console").await;
    assert_eq!(screen_data(&page.text())["links"][0]["symbol"], "camera");

    let page = site.browser.get("/console/links/new").await;
    assert_eq!(screen_data(&page.text())["stack"], json!(["camera"]));

    let address = format!("/console/links/{}/edit", link.id);
    let page = site.browser.get(&address).await;
    assert_eq!(screen_data(&page.text())["link"]["symbol"], "camera");
}

#[tokio::test]
async fn an_unknown_link_cannot_be_edited() {
    let site = Site::open_as_owner().await;
    for address in ["/console/links/7/edit", "/console/links/seven/edit"] {
        let page = site.browser.get(address).await;
        page.assert_status_not_found();
        page.assert_text_contains("Signal lost");
    }
}

#[tokio::test]
async fn a_hostile_name_cannot_leave_the_data() {
    let site = Site::open_as_owner().await;
    let name = "</script><img onerror>";
    let link = site.add(name).await;
    for address in ["/console", &format!("/console/links/{}/edit", link.id)] {
        let page = site.browser.get(address).await.text();
        assert!(!page.contains("<img"), "{address}");
        let data = screen_data(&page);
        let link = data["links"].get(0).unwrap_or(&data["link"]);
        assert_eq!(link["name"], name, "{address}");
    }
}

#[tokio::test]
async fn no_page_of_the_console_is_kept() {
    let site = Site::open_as_owner().await;
    for address in ["/console", "/console/links/new", "/console/links/7/edit"] {
        let page = site.browser.get(address).await;
        page.assert_header(CACHE_CONTROL, "no-store");
    }
}

#[tokio::test]
async fn the_page_editor_starts_with_what_is_stored() {
    let site = Site::open_as_owner().await;
    let page = site.browser.get("/console/page").await;
    page.assert_text_contains("<title>Edit page - ");
    page.assert_text_contains(r#"data-screen="page""#);
    assert_eq!(
        screen_data(&page.text())["page"],
        json!({
            "handle": "[YOUR HANDLE]",
            "tagline": "My photos, my threads, my bookshelf.",
            "badge": "",
            "intro_title": "",
            "intro_text": "",
            "hero": [],
            "note": "",
            "theme": "white",
        })
    );
}
