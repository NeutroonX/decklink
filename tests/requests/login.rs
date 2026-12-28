use axum::http::{StatusCode, header::RETRY_AFTER};
use loco_rs::prelude::cookie::SameSite;

use crate::support::{PASSWORD, Site, at_once};

const SESSION: &str = "decklink_session";

/// A site whose owner has a password and is not signed in.
async fn locked() -> Site {
    let site = Site::open().await;
    site.set_password().await;
    site
}

/// Tries a password as the visitor whom the proxy knows by `address`.
async fn log_in(site: &Site, address: &str, password: &str) -> StatusCode {
    let request = site.browser.post("/console/login");
    let request = request.add_header("x-forwarded-for", address);
    request.form(&[("password", password)]).await.status_code()
}

#[tokio::test]
async fn the_right_password_opens_the_console() {
    let site = locked().await;
    let form = [("password", PASSWORD)];
    let answer = site.browser.post("/console/login").form(&form).await;
    answer.assert_status_see_other();
    answer.assert_header("location", "/console");
    site.browser.get("/console").await.assert_status_ok();
}

#[tokio::test]
async fn the_session_cookie_is_out_of_reach_for_scripts_and_other_sites() {
    let site = locked().await;
    let form = [("password", PASSWORD)];
    let answer = site.browser.post("/console/login").form(&form).await;
    let cookie = answer.cookie(SESSION);
    assert_eq!(cookie.http_only(), Some(true));
    assert_eq!(cookie.same_site(), Some(SameSite::Lax));
    assert_eq!(cookie.max_age().unwrap().whole_days(), 30);
}

#[tokio::test]
async fn a_wrong_password_opens_nothing() {
    let site = locked().await;
    for password in ["wrong", "", "Correct horse battery"] {
        let form = [("password", password)];
        let answer = site.browser.post("/console/login").form(&form).await;
        answer.assert_status_unauthorized();
        answer.assert_text_contains("That password is wrong.");
        assert!(answer.maybe_cookie(SESSION).is_none());
    }
    let answer = site.browser.get("/console").await;
    answer.assert_header("location", "/console/login");
}

#[tokio::test]
async fn without_a_password_the_login_says_how_to_set_one() {
    let site = Site::open().await;
    let help = "Set a password on the server first: decklink task owner:password";
    let page = site.browser.get("/console/login").await;
    page.assert_status_ok();
    page.assert_text_contains(help);

    let form = [("password", "")];
    let answer = site.browser.post("/console/login").form(&form).await;
    answer.assert_status_unauthorized();
    answer.assert_text_contains(help);
}

#[tokio::test]
async fn the_login_page_sends_the_owner_on_to_the_console() {
    let site = Site::open_as_owner().await;
    let answer = site.browser.get("/console/login").await;
    answer.assert_status_see_other();
    answer.assert_header("location", "/console");
}

#[tokio::test]
async fn logging_out_ends_the_session() {
    let site = Site::open_as_owner().await;
    let answer = site.browser.post("/console/logout").await;
    answer.assert_status_see_other();
    answer.assert_header("location", "/");
    let answer = site.browser.get("/console").await;
    answer.assert_header("location", "/console/login");
}

#[tokio::test]
async fn a_new_password_ends_every_session() {
    let site = Site::open_as_owner().await;
    site.browser.get("/console").await.assert_status_ok();
    let owner = site.owner().await;
    owner
        .set_password(&site.ctx.db, "0123456789")
        .await
        .unwrap();
    let answer = site.browser.get("/console").await;
    answer.assert_header("location", "/console/login");
}

#[tokio::test]
async fn a_session_cookie_cannot_be_made_up() {
    let site = Site::open().await;
    let key = site.owner().await.session_key;
    let forged = format!("{SESSION}=%7B%22_uid%22%3A%22{key}%22%7D");
    let request = site.browser.get("/console").add_header("cookie", forged);
    request.await.assert_header("location", "/console/login");
}

#[tokio::test]
async fn five_wrong_passwords_close_the_login_for_that_address_only() {
    let site = locked().await;
    for _ in 0..5 {
        let answer = log_in(&site, "203.0.113.7", "wrong").await;
        assert_eq!(answer, StatusCode::UNAUTHORIZED);
    }
    let answer = log_in(&site, "203.0.113.7", PASSWORD).await;
    assert_eq!(answer, StatusCode::TOO_MANY_REQUESTS);
    let answer = log_in(&site, "203.0.113.8", PASSWORD).await;
    assert_eq!(answer, StatusCode::SEE_OTHER);
}

#[tokio::test]
async fn a_closed_login_says_when_it_opens() {
    let site = locked().await;
    let form = [("password", "wrong")];
    for _ in 0..5 {
        site.browser.post("/console/login").form(&form).await;
    }
    let answer = site.browser.post("/console/login").form(&form).await;
    answer.assert_status_too_many_requests();
    answer.assert_text_contains("Too many wrong passwords. Try again in 15 min.");
    let seconds: u32 = answer
        .header(RETRY_AFTER)
        .to_str()
        .unwrap()
        .parse()
        .unwrap();
    assert!((890..=900).contains(&seconds), "{seconds}");
}

#[tokio::test]
async fn an_ipv6_network_shares_its_tries() {
    let site = locked().await;
    for host in 1..=5 {
        log_in(&site, &format!("2001:db8:1:2::{host}"), "wrong").await;
    }
    let answer = log_in(&site, "2001:db8:1:2:ffff::1", PASSWORD).await;
    assert_eq!(answer, StatusCode::TOO_MANY_REQUESTS);
    let answer = log_in(&site, "2001:db8:1:3::1", PASSWORD).await;
    assert_eq!(answer, StatusCode::SEE_OTHER);
}

/// What the visitor sent stands before the address that the proxy adds.
#[tokio::test]
async fn made_up_addresses_bring_no_new_tries() {
    let site = locked().await;
    for number in 1..=5 {
        log_in(&site, &format!("198.51.100.{number}, 203.0.113.7"), "wrong").await;
    }
    let answer = log_in(&site, "198.51.100.6, 203.0.113.7", PASSWORD).await;
    assert_eq!(answer, StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn passwords_sent_at_the_same_time_all_count() {
    let site = locked().await;
    let tries = (0..12).map(|_| {
        let request = site.browser.post("/console/login");
        request.form(&[("password", "wrong")]).into_future()
    });
    let answers = at_once(tries).await;
    let checked = answers
        .iter()
        .filter(|answer| answer.status_code() == StatusCode::UNAUTHORIZED);
    assert_eq!(checked.count(), 5);
}
