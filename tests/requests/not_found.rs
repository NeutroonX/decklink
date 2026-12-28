use serde_json::{Value, json};

use crate::support::Site;

#[tokio::test]
async fn an_unknown_address_is_the_signal_lost_page() {
    let site = Site::open().await;
    for address in ["/nowhere", "/console/nowhere", "/index.php", "/_ping"] {
        let page = site.browser.get(address).await;
        page.assert_status_not_found();
        page.assert_text_contains("Signal lost");
    }
}

#[tokio::test]
async fn the_page_does_not_repeat_the_unknown_address() {
    let site = Site::open().await;
    let page = site.browser.get("/nowhere-at-all").await.text();
    assert!(!page.contains("nowhere-at-all"));
}

#[tokio::test]
async fn an_unknown_address_of_the_api_is_answered_in_json() {
    let site = Site::open().await;
    let answer = site.browser.get("/console/api/nowhere").await;
    answer.assert_status_not_found();
    assert_eq!(answer.json::<Value>(), json!({"error": "not_found"}));
}

#[tokio::test]
async fn a_missing_file_is_not_found() {
    let site = Site::open().await;
    let answer = site.browser.get("/static/build/nothing.js").await;
    answer.assert_status_not_found();
}
