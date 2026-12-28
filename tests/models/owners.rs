use decklink::models::{hero::Hero, owners::PageChanges, refusal::Refusal};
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
    assert_eq!(owner.view, "list");
    assert_eq!([owner.intro_title, owner.intro_text], [""; 2]);
    assert_eq!([owner.badge, owner.note], [""; 2]);
    assert_eq!(owner.hero, Hero::default());
    assert_eq!(owner.password_hash, None);
}

#[tokio::test]
async fn the_words_change_together_or_alone() {
    let site = Site::open().await;
    let owner = site.owner().await;
    let owner = owner
        .change_page(
            &site.ctx.db,
            &PageChanges {
                handle: Some(" Vee ".to_string()),
                tagline: Some("Hello".to_string()),
                ..PageChanges::default()
            },
        )
        .await
        .unwrap();
    assert_eq!(
        (owner.handle.as_str(), owner.tagline.as_str()),
        ("Vee", "Hello")
    );
    owner
        .change_page(
            &site.ctx.db,
            &PageChanges {
                tagline: Some(String::new()),
                badge: Some("//Vee".to_string()),
                ..PageChanges::default()
            },
        )
        .await
        .unwrap();
    let owner = site.owner().await;
    assert_eq!((owner.handle.as_str(), owner.tagline.as_str()), ("Vee", ""));
    assert_eq!(owner.badge, "//Vee");
}

#[tokio::test]
async fn the_words_have_limits() {
    let site = Site::open().await;
    let owner = site.owner().await;
    let long = "e".repeat(241);
    let refusal = owner
        .clone()
        .change_page(
            &site.ctx.db,
            &PageChanges {
                handle: Some(long[..33].to_string()),
                tagline: Some(long[..81].to_string()),
                intro_title: Some(long[..41].to_string()),
                badge: Some(long[..17].to_string()),
                note: Some(long.clone()),
                ..PageChanges::default()
            },
        )
        .await
        .unwrap_err();
    assert_eq!(
        words(refusal),
        "Keep the badge to 16 characters.\nKeep the handle to 32 characters.\nKeep the title to 40 characters.\nKeep the note to 240 characters.\nKeep the tagline to 80 characters."
    );
    let refusal = owner
        .change_page(
            &site.ctx.db,
            &PageChanges {
                handle: Some(" ".to_string()),
                badge: Some("caf\u{e9}".to_string()),
                ..PageChanges::default()
            },
        )
        .await
        .unwrap_err();
    assert_eq!(
        words(refusal),
        "The badge can only have plain letters, digits and signs.\nThe handle cannot be empty."
    );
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
