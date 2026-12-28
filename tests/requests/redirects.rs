use axum::http::{
    Method, StatusCode,
    header::{CACHE_CONTROL, LOCATION, REFERRER_POLICY},
};

use crate::support::{Site, at_once};

async fn clicks(site: &Site) -> i64 {
    site.deck().await.iter().map(|link| link.clicks).sum()
}

#[tokio::test]
async fn a_visit_leads_to_the_link_and_counts_once() {
    let site = Site::open().await;
    site.add("Reddit").await;
    let answer = site.browser.get("/go/reddit").await;
    answer.assert_status(StatusCode::FOUND);
    answer.assert_header(LOCATION, "https://www.reddit.com/user/you");
    assert_eq!(clicks(&site).await, 1);
}

#[tokio::test]
async fn visits_at_the_same_time_all_count() {
    let site = Site::open().await;
    site.add("Reddit").await;
    at_once((0..10).map(|_| site.browser.get("/go/reddit").into_future())).await;
    assert_eq!(clicks(&site).await, 10);
}

#[tokio::test]
async fn a_head_request_does_not_count() {
    let site = Site::open().await;
    site.add("Reddit").await;
    let answer = site.browser.method(Method::HEAD, "/go/reddit").await;
    answer.assert_status(StatusCode::FOUND);
    answer.assert_header(LOCATION, "https://www.reddit.com/user/you");
    assert_eq!(clicks(&site).await, 0);
}

#[tokio::test]
async fn a_page_loaded_in_advance_does_not_count() {
    let site = Site::open().await;
    site.add("Reddit").await;
    for (name, value) in [
        ("sec-purpose", "prefetch"),
        ("sec-purpose", "prefetch;prerender"),
        ("purpose", "prefetch"),
        ("x-purpose", "preview"),
        ("x-moz", "prefetch"),
    ] {
        let request = site.browser.get("/go/reddit").add_header(name, value);
        request.await.assert_status(StatusCode::FOUND);
    }
    assert_eq!(clicks(&site).await, 0);
}

#[tokio::test]
async fn hidden_and_unknown_links_lead_nowhere() {
    let site = Site::open().await;
    let link = site.add("Reddit").await;
    site.hide(link).await;
    for address in ["/go/reddit", "/go/unknown", "/go/%FF", "/go/"] {
        let answer = site.browser.get(address).await;
        answer.assert_status_not_found();
        answer.assert_text_contains("Signal lost");
        assert_eq!(answer.maybe_header(LOCATION), None);
    }
    assert_eq!(clicks(&site).await, 0);
}

#[tokio::test]
async fn a_redirect_is_not_kept_listed_or_told_where_it_came_from() {
    let site = Site::open().await;
    site.add("Reddit").await;
    let answer = site.browser.get("/go/reddit").await;
    answer.assert_header(CACHE_CONTROL, "no-store");
    answer.assert_header("x-robots-tag", "noindex");
    answer.assert_header(REFERRER_POLICY, "strict-origin-when-cross-origin");
}
