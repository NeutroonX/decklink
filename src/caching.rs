//! What browsers may keep, and for how long.

use axum::{
    extract::Request,
    http::{
        HeaderValue, StatusCode,
        header::{CACHE_CONTROL, CONTENT_TYPE},
    },
    middleware::Next,
    response::Response,
};

/// For the console and for redirects, which would not be counted if a browser remembered them.
pub async fn never(mut response: Response) -> Response {
    response
        .headers_mut()
        .insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

/// Built files get a new name when they change, so a browser can keep them for good. Their list,
/// `manifest.json`, keeps its name and lies outside of `assets/`.
///
/// Loco answers a missing file with the text of `404.html` but with status 200. Nothing else under
/// `/static` is a page, so a page there means the file is missing.
pub async fn static_files(request: Request, next: Next) -> Response {
    let path = request.uri().path();
    let is_static = path.starts_with("/static/");
    let is_built = path.starts_with("/static/build/assets/");
    let mut response = next.run(request).await;

    if is_static && is_page(&response) {
        *response.status_mut() = StatusCode::NOT_FOUND;
    } else if is_built && !response.status().is_client_error() {
        response.headers_mut().insert(
            CACHE_CONTROL,
            HeaderValue::from_static("public, max-age=31536000, immutable"),
        );
    }
    response
}

fn is_page(response: &Response) -> bool {
    response
        .headers()
        .get(CONTENT_TYPE)
        .is_some_and(|kind| kind.as_bytes().starts_with(b"text/html"))
}

#[cfg(test)]
mod tests {
    use axum::{Router, middleware::from_fn, response::Html, routing::get};
    use loco_rs::TestServer;

    use super::*;

    /// Files as Loco serves them: a missing one is a page.
    fn files() -> TestServer {
        let files = Router::new()
            .route(
                "/static/build/assets/main-1a2b3c.js",
                get(|| async { "script" }),
            )
            .route("/static/build/manifest.json", get(|| async { "list" }))
            .route("/static/favicon.svg", get(|| async { "icon" }))
            .fallback(|| async { Html("missing") })
            .layer(from_fn(static_files));
        TestServer::new(files).unwrap()
    }

    #[tokio::test]
    async fn built_files_are_kept_for_good() {
        let file = files().get("/static/build/assets/main-1a2b3c.js").await;
        file.assert_header(CACHE_CONTROL, "public, max-age=31536000, immutable");
    }

    #[tokio::test]
    async fn other_files_can_change() {
        for name in ["/static/favicon.svg", "/static/build/manifest.json"] {
            let file = files().get(name).await;
            file.assert_status_ok();
            assert_eq!(file.maybe_header(CACHE_CONTROL), None, "{name}");
        }
    }

    #[tokio::test]
    async fn a_missing_file_is_not_found_and_not_kept() {
        let file = files().get("/static/build/assets/main-old.js").await;
        file.assert_status_not_found();
        assert_eq!(file.maybe_header(CACHE_CONTROL), None);
    }
}
