use decklink::models::refusal::Refusal;
use loco_rs::{Error, hash::verify_password};

use crate::support::Site;

/// What the owner reads in the terminal.
fn words(refusal: Refusal) -> String {
    Error::from(refusal).to_string()
}

#[tokio::test]
async fn a_new_site_has_an_owner_without_a_password() {
    let owner = Site::open().await.owner().await;
    assert_eq!(owner.handle, "[YOUR HANDLE]");
    assert_eq!(owner.tagline, "My photos, my threads, my bookshelf.");
    assert_eq!(owner.password_hash, None);
}

#[tokio::test]
async fn handle_and_tagline_change_together_or_alone() {
    let site = Site::open().await;
    let owner = site.owner().await;
    let owner = owner
        .set_profile(&site.ctx.db, Some(" Vee "), Some("Hello"))
        .await
        .unwrap();
    assert_eq!(
        (owner.handle.as_str(), owner.tagline.as_str()),
        ("Vee", "Hello")
    );
    owner
        .set_profile(&site.ctx.db, None, Some(""))
        .await
        .unwrap();
    let owner = site.owner().await;
    assert_eq!((owner.handle.as_str(), owner.tagline.as_str()), ("Vee", ""));
}

#[tokio::test]
async fn handle_and_tagline_have_limits() {
    let site = Site::open().await;
    let owner = site.owner().await;
    let (handle, tagline) = ("é".repeat(33), "é".repeat(81));
    let refusal = owner
        .clone()
        .set_profile(&site.ctx.db, Some(&handle), Some(&tagline))
        .await
        .unwrap_err();
    assert_eq!(
        words(refusal),
        "Keep the handle to 32 characters.\nKeep the tagline to 80 characters."
    );
    let refusal = owner
        .set_profile(&site.ctx.db, Some(" "), None)
        .await
        .unwrap_err();
    assert_eq!(words(refusal), "The handle cannot be empty.");
}

#[tokio::test]
async fn a_password_has_at_least_10_characters() {
    let site = Site::open().await;
    let owner = site.owner().await;
    let refusal = owner
        .set_password(&site.ctx.db, "ééééééééé")
        .await
        .unwrap_err();
    assert_eq!(words(refusal), "Use at least 10 characters.");
    assert_eq!(site.owner().await.password_hash, None);
}

#[tokio::test]
async fn a_new_password_is_stored_as_a_hash_and_replaces_the_session_key() {
    let site = Site::open().await;
    let before = site.owner().await;
    let key = before.session_key.clone();
    before
        .set_password(&site.ctx.db, "0123456789")
        .await
        .unwrap();
    let owner = site.owner().await;
    let hash = owner.password_hash.unwrap();
    assert!(hash.starts_with("$argon2id$"));
    assert!(verify_password("0123456789", &hash));
    assert_ne!(owner.session_key, key);
}
