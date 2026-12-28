use axum::http::{
    StatusCode,
    header::{CACHE_CONTROL, COOKIE, SET_COOKIE, USER_AGENT},
};
use decklink::models::visits::Model;
use serde_json::{Value, json};

use crate::support::Site;

/// All visits and people so far.
async fn all(site: &Site) -> (i64, i64) {
    let count = Model::count(&site.ctx.db, 0).await.unwrap();
    (count.visits, count.people)
}

/// Somebody opens the page. They bring their cookie, or get one.
async fn visit(site: &Site, cookie: Option<&str>, address: &str) -> String {
    let mut request = site.browser.post("/visit").do_not_save_cookies();
    request = request
        .clear_cookies()
        .add_header("x-forwarded-for", address);
    if let Some(cookie) = cookie {
        request = request.add_header(COOKIE, cookie);
    }
    let answer = request.await;
    answer.assert_status(StatusCode::NO_CONTENT);
    answer.assert_header(CACHE_CONTROL, "no-store");
    let cookie = answer.header(SET_COOKIE).to_str().unwrap().to_string();
    for rule in [
        "HttpOnly",
        "SameSite=Lax",
        "Path=/visit",
        "Max-Age=34560000",
    ] {
        assert!(cookie.contains(rule), "{rule} in {cookie}");
    }
    cookie.split(';').next().unwrap().to_string()
}

#[tokio::test]
async fn a_person_whose_address_changes_is_still_one_person() {
    let site = Site::open().await;
    let cookie = visit(&site, None, "203.0.113.7").await;
    let same = visit(&site, Some(&cookie), "198.51.100.1").await;
    assert_eq!(same, cookie);
    assert_eq!(all(&site).await, (1, 1));
}

#[tokio::test]
async fn two_people_behind_one_address_are_two() {
    let site = Site::open().await;
    let first = visit(&site, None, "203.0.113.7").await;
    let second = visit(&site, None, "203.0.113.7").await;
    assert_ne!(first, second);
    assert_eq!(all(&site).await, (2, 2));
}

#[tokio::test]
async fn a_made_up_cookie_is_replaced() {
    let site = Site::open().await;
    let made_up = "decklink_visitor=somebody";
    let cookie = visit(&site, Some(made_up), "203.0.113.7").await;
    assert!(!cookie.contains("somebody"), "{cookie}");
}

#[tokio::test]
async fn fetching_the_page_alone_is_no_visit() {
    let site = Site::open().await;
    site.browser.get("/").await.assert_status_ok();
    assert_eq!(all(&site).await, (0, 0));
}

#[tokio::test]
async fn the_owner_and_search_engines_do_not_count() {
    let site = Site::open_as_owner().await;
    let answer = site.browser.post("/visit").await;
    answer.assert_status(StatusCode::NO_CONTENT);
    assert_eq!(answer.maybe_header(SET_COOKIE), None);

    let site = Site::open().await;
    let engine = "Mozilla/5.0 (compatible; Googlebot/2.1; +http://www.google.com/bot.html)";
    let request = site.browser.post("/visit").add_header(USER_AGENT, engine);
    let answer = request.await;
    answer.assert_status(StatusCode::NO_CONTENT);
    assert_eq!(answer.maybe_header(SET_COOKIE), None);
    assert_eq!(all(&site).await, (0, 0));
}

#[tokio::test]
async fn the_owner_sees_today_and_all_time() {
    let site = Site::open_as_owner().await;
    let today = 1_800_000_000;
    for (visitor, time) in [("ann", today - 9000), ("ann", today), ("ben", today + 5)] {
        Model::record(&site.ctx.db, visitor, time).await.unwrap();
    }
    let address = format!("/console/api/visits?since={today}");
    let answer = site.browser.get(&address).await;
    answer.assert_status_ok();
    assert_eq!(
        answer.json::<Value>(),
        json!({
            "today": {"visits": 2, "people": 2},
            "all": {"visits": 3, "people": 2},
        })
    );
}
