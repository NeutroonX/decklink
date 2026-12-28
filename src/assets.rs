//! Finds the built file behind a source file of the frontend.
//!
//! Vite gives a built file a new name whenever it changes, and lists the names in a manifest.

use std::{
    collections::HashMap,
    sync::{LazyLock, Once},
};

use serde::Deserialize;

/// The built files by the path of their source.
type Manifest = HashMap<String, BuiltFile>;

#[derive(Deserialize)]
struct BuiltFile {
    file: String,
}

/// The address of the file built from `path`, like `src/styles/main.css`.
///
/// Without a build the address keeps the path of the source. Pages then come without styles, but
/// the server and its tests run without Bun.
pub fn url(path: &str) -> String {
    static WARNING: Once = Once::new();
    let file = built_file(path).unwrap_or_else(|| {
        WARNING.call_once(|| {
            tracing::warn!(path, "not in the frontend's manifest, run `bun run build`");
        });
        path.to_string()
    });
    format!("/static/build/{file}")
}

/// Debug builds read the manifest every time, so a new frontend shows without a restart.
fn built_file(path: &str) -> Option<String> {
    static MANIFEST: LazyLock<Manifest> = LazyLock::new(read_manifest);
    let current;
    let manifest = if cfg!(debug_assertions) {
        current = read_manifest();
        &current
    } else {
        &*MANIFEST
    };
    manifest.get(path).map(|built| built.file.clone())
}

fn read_manifest() -> Manifest {
    manifest_text()
        .and_then(|text| serde_json::from_slice(&text).ok())
        .unwrap_or_default()
}

#[cfg(not(feature = "embedded"))]
fn manifest_text() -> Option<Vec<u8>> {
    std::fs::read("assets/static/build/manifest.json").ok()
}

#[cfg(feature = "embedded")]
fn manifest_text() -> Option<Vec<u8>> {
    use loco_rs::controller::middleware::static_assets::get_embedded_static_assets;

    get_embedded_static_assets()
        .get("/static/build/manifest.json")
        .map(|text| text.to_vec())
}
