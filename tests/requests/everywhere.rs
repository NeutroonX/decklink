//! What holds for every address of the site.

use axum::http::{Method, StatusCode, header::CONTENT_ENCODING};
use decklink::app::App;
use loco_rs::app::Hooks;

use crate::support::Site;

/// The addresses that need the owner, with every method they know.
fn owners_routes(site: &Site, id: i64) -> Vec<(Method, String)> {
    let routes = App::routes(&site.ctx).collect().into_iter();
    routes
        .filter(|route| route.uri.starts_with("/console"))
        .filter(|route| !["/console/login", "/console/logout"].contains(&route.uri.as_str()))
        .flat_map(|route| {
            let uri = route.uri.replace("{id}", &id.to_string());
            let methods = route.actions.into_iter();
            methods.map(move |method| (method, uri.clone()))
        })
        .collect()
}

/// Whoever adds a public address has to add it here too.
#[tokio::test]
async fn everything_else_is_open_on_purpose() {
    let site = Site::open().await;
    let owners = owners_routes(&site, 1);
    let mut open: Vec<_> = App::routes(&site.ctx)
        .collect()
        .into_iter()
        .map(|route| route.uri.replace("{id}", "1"))
        .filter(|uri| owners.iter().all(|(_, address)| address != uri))
        .collect();
    open.sort_unstable();
    assert_eq!(
        open,
        [
            "/",
            "/_health",
            "/console/login",
            "/console/logout",
            "/go/{slug}",
            "/robots.txt",
            "/visit",
        ]
    );
}

#[tokio::test]
async fn a_stranger_gets_nowhere_in_the_console() {
    let site = Site::open().await;
    let link = site.add("Reddit").await;
    let routes = owners_routes(&site, link.id);
    assert_eq!(routes.len(), 11, "{routes:?}");

    for (method, address) in routes {
        let answer = site.browser.method(method.clone(), &address).await;
        if address.starts_with("/console/api/") {
            answer.assert_status_unauthorized();
            answer.assert_text(r#"{"error":"signed_out"}"#);
        } else {
            answer.assert_status_see_other();
            answer.assert_header("location", "/console/login");
        }
        answer.assert_header("cache-control", "no-store");
    }
    assert_eq!(site.deck().await, [link]);
}

#[tokio::test]
async fn other_sites_cannot_act_for_the_owner() {
    let site = Site::open_as_owner().await;
    let link = site.add("Reddit").await;
    let mut routes = owners_routes(&site, link.id);
    routes.retain(|(method, _)| method != Method::GET);
    routes.push((Method::POST, "/console/login".to_string()));
    routes.push((Method::POST, "/console/logout".to_string()));

    for (method, address) in routes {
        for (header, value) in [
            ("sec-fetch-site", "cross-site"),
            ("sec-fetch-site", "same-site"),
            // Browsers from before 2023 only send this one.
            ("origin", "https://evil.example"),
        ] {
            let request = site.browser.method(method.clone(), &address);
            let answer = request.add_header(header, value).await;
            answer.assert_status_forbidden();
        }
    }
    assert_eq!(site.deck().await, [link]);
}

#[tokio::test]
async fn the_console_itself_can_act_for_the_owner() {
    let site = Site::open_as_owner().await;
    let link = site.add("Reddit").await;
    let request = site
        .browser
        .delete(&format!("/console/api/links/{}", link.id));
    let request = request.add_header("sec-fetch-site", "same-origin");
    request.await.assert_status(StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn every_answer_carries_the_security_headers() {
    let site = Site::open().await;
    site.add("Reddit").await;
    for address in [
        "/",
        "/go/reddit",
        "/nowhere",
        "/robots.txt",
        "/console",
        "/console/login",
        "/console/api/links",
        "/static/404.html",
    ] {
        let answer = site.browser.get(address).await;
        answer.assert_header(
            "content-security-policy",
            "default-src 'none'; script-src 'self'; style-src 'self'; \
             style-src-attr 'unsafe-inline'; img-src 'self' data:; font-src 'self'; \
             connect-src 'self'; form-action 'self'; base-uri 'none'; frame-ancestors 'none'",
        );
        answer.assert_header("referrer-policy", "strict-origin-when-cross-origin");
        answer.assert_header("x-content-type-options", "nosniff");
        assert_eq!(answer.maybe_header("x-powered-by"), None);
    }
}

#[tokio::test]
async fn pages_are_compressed() {
    let site = Site::open().await;
    let request = site.browser.get("/").add_header("accept-encoding", "gzip");
    request.await.assert_header(CONTENT_ENCODING, "gzip");
}

#[tokio::test]
async fn crawlers_stay_out_of_the_console_the_redirects_and_the_count() {
    let site = Site::open().await;
    let robots = site.browser.get("/robots.txt").await;
    robots.assert_header("content-type", "text/plain; charset=utf-8");
    robots.assert_text("User-agent: *\nDisallow: /go/\nDisallow: /visit\nDisallow: /console\n");
}

#[tokio::test]
async fn the_deploy_check_finds_a_healthy_site() {
    let site = Site::open().await;
    site.browser.get("/_health").await.assert_status_ok();
}
