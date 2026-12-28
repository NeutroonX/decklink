use axum::http::header::{CACHE_CONTROL, COOKIE, SET_COOKIE};

use decklink::models::{
    hero::{Hero, HeroCard},
    owners::PageChanges,
};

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
    for view in ["list", "grid"] {
        site.show_as(view).await;
        let page = site.browser.get("/").await.text();
        assert!(page.contains(&format!(r#"class="{view}""#)));
        assert_eq!(cards(&page), ["instagram", "reddit", "goodreads"], "{view}");
        for text in ["Instagram", "Reddit", "Goodreads", "Threads"] {
            assert!(page.contains(text), "{text} in the {view}");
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
        .change_page(
            &site.ctx.db,
            &PageChanges {
                handle: Some("Vee".to_string()),
                tagline: Some("Only the good parts.".to_string()),
                badge: Some("//Vee".to_string()),
                intro_title: Some("Who is this".to_string()),
                intro_text: Some("Somebody.".to_string()),
                note: Some("NOTE // By hand.".to_string()),
                hero: None,
                theme: None,
            },
        )
        .await
        .unwrap();
    let page = site.browser.get("/").await.text();
    assert!(page.contains("<title>Vee</title>"));
    assert!(page.contains(r#"content="Only the good parts.""#));
    assert!(page.contains(r#"aria-label="//Vee""#));
    assert!(page.contains(r#"aria-label="NOTE""#));
    assert!(page.contains("By hand."));
    assert!(page.contains("<h2>Who is this</h2>"));
    assert!(page.contains("<p>Somebody.</p>"));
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
async fn the_owner_picks_the_theme_of_every_page() {
    let site = Site::open().await;
    let changes = PageChanges {
        theme: Some("black".to_string()),
        ..Default::default()
    };
    let owner = site.owner().await;
    owner.change_page(&site.ctx.db, &changes).await.unwrap();
    for address in ["/", "/console/login", "/nothing-here"] {
        let page = site.browser.get(address).await;
        page.assert_text_contains(r#"data-theme="black""#);
    }
}

#[tokio::test]
async fn a_visitor_cannot_change_the_view_or_the_theme() {
    let site = Site::open().await;
    let request = site.browser.get("/?view=grid&theme=black");
    let page = request.add_header(COOKIE, "theme=black").await;
    page.assert_text_contains(r#"class="list""#);
    page.assert_text_contains(r#"data-theme="white""#);
    assert_eq!(page.maybe_header(SET_COOKIE), None);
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
    for view in ["list", "grid"] {
        site.show_as(view).await;
        let page = site.browser.get("/").await.text();
        assert!(page.contains("&lt;img onerror&gt;"), "{view}");
        assert!(!page.contains("<img"), "{view}");
    }
}

#[tokio::test]
async fn hero_cards_stand_above_the_links_and_only_move_when_there_are_two() {
    let site = Site::open().await;
    let show = async |titles: &[&str]| {
        let cards = titles.iter().map(|title| HeroCard {
            title: (*title).to_string(),
            url: "example.com/post".to_string(),
            symbol: "pen".to_string(),
            ..HeroCard::default()
        });
        let changes = PageChanges {
            hero: Some(Hero(cards.collect())),
            ..PageChanges::default()
        };
        let owner = site.owner().await;
        owner.change_page(&site.ctx.db, &changes).await.unwrap();
        site.browser.get("/").await.text()
    };
    assert!(!show(&[]).await.contains("hero"));

    let one = show(&["<b>First</b>"]).await;
    assert!(one.contains(r#"href="https://example.com/post""#));
    assert!(one.contains("&lt;b&gt;First&lt;"));
    assert!(!one.contains("hero-controls"));

    let two = show(&["First", "Second"]).await;
    assert!(two.contains("hero-controls"));
    assert!(two.find("First") < two.find("Second"));
}
