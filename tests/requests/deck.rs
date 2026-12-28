use axum::http::header::{CACHE_CONTROL, SET_COOKIE};

use crate::support::Site;

/// Where the cards on a page lead, from the first to the last.
fn cards(page: &str) -> Vec<&str> {
    page.split(r#"href="/go/"#)
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .collect()
}

#[tokio::test]
async fn a_new_deck_has_no_cards() {
    let site = Site::open().await;
    let page = site.browser.get("/").await;
    page.assert_status_ok();
    assert_eq!(cards(&page.text()), [""; 0]);
}

#[tokio::test]
async fn both_views_show_the_cards_in_the_order_of_the_deck() {
    let site = Site::open().await;
    for name in ["Instagram", "Reddit", "Goodreads"] {
        site.add(name).await;
    }
    for address in ["/?view=list", "/?view=grid"] {
        let page = site.browser.get(address).await.text();
        assert_eq!(
            cards(&page),
            ["instagram", "reddit", "goodreads"],
            "{address}"
        );
        for text in ["Instagram", "Reddit", "Goodreads", "Threads"] {
            assert!(page.contains(text), "{text} in {address}");
        }
    }
}

#[tokio::test]
async fn hidden_cards_are_not_shown() {
    let site = Site::open().await;
    let secret = site.add("Secret").await;
    site.hide(secret).await;
    site.add("Reddit").await;
    let page = site.browser.get("/").await.text();
    assert_eq!(cards(&page), ["reddit"]);
    assert!(!page.contains("Secret"));
}

#[tokio::test]
async fn the_page_carries_the_owners_words_and_its_own_address() {
    let site = Site::open().await;
    let owner = site.owner().await;
    owner
        .set_profile(&site.ctx.db, Some("Vee"), Some("Only the good parts."))
        .await
        .unwrap();
    let page = site.browser.get("/").await.text();
    assert!(page.contains("<title>Vee</title>"));
    assert!(page.contains("Only the good parts."));
    assert!(page.contains(&format!("{}/", site.ctx.config.server.host)));
}

#[tokio::test]
async fn a_visitor_starts_with_a_white_list_and_gets_no_cookie() {
    let site = Site::open().await;
    let page = site.browser.get("/").await;
    page.assert_text_contains(r#"data-theme="white""#);
    page.assert_text_contains(r#"class="list""#);
    assert_eq!(page.maybe_header(SET_COOKIE), None);
}

#[tokio::test]
async fn view_and_theme_are_remembered() {
    let site = Site::open().await;
    site.browser.get("/?view=grid&theme=black").await;
    let page = site.browser.get("/").await;
    page.assert_text_contains(r#"data-theme="black""#);
    page.assert_text_contains(r#"class="grid""#);
    assert_eq!(page.maybe_header(SET_COOKIE), None);
}

#[tokio::test]
async fn the_deck_opens_on_a_plain_visit_only() {
    let site = Site::open().await;
    let opens = async |address| {
        let page = site.browser.get(address).await.text();
        page.contains("data-opening")
    };
    assert!(opens("/").await);
    assert!(!opens("/?theme=black").await);
    assert!(!opens("/?view=list").await);
}

#[tokio::test]
async fn a_browser_asks_again_before_it_shows_a_kept_page() {
    let site = Site::open().await;
    let page = site.browser.get("/").await;
    page.assert_header(CACHE_CONTROL, "private, no-cache");
}

#[tokio::test]
async fn a_hostile_name_is_only_text() {
    let site = Site::open().await;
    site.add("</script><img onerror>").await;
    for address in ["/?view=list", "/?view=grid"] {
        let page = site.browser.get(address).await.text();
        assert!(page.contains("&lt;img onerror&gt;"), "{address}");
        assert!(!page.contains("<img"), "{address}");
    }
}
