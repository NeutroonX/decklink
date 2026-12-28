use decklink::models::visits::{Count, Model};

use crate::support::Site;

const MINUTE: i64 = 60;
const DAY: i64 = 24 * 60 * MINUTE;

/// Some moment. No test depends on the clock.
const NOW: i64 = 1_800_000_000;

async fn count(site: &Site, since: i64) -> (i64, i64) {
    let Count { visits, people } = Model::count(&site.ctx.db, since).await.unwrap();
    (visits, people)
}

async fn record(site: &Site, visitor: &str, now: i64) {
    Model::record(&site.ctx.db, visitor, now).await.unwrap();
}

#[tokio::test]
async fn nobody_was_on_a_new_page() {
    assert_eq!(count(&Site::open().await, 0).await, (0, 0));
}

#[tokio::test]
async fn whoever_comes_back_is_one_person_with_two_visits() {
    let site = Site::open().await;
    record(&site, "ann", NOW).await;
    record(&site, "ben", NOW).await;
    record(&site, "ann", NOW + 30 * MINUTE).await;
    assert_eq!(count(&site, 0).await, (3, 2));
}

#[tokio::test]
async fn a_visit_goes_on_until_half_an_hour_passes_without_a_look() {
    let site = Site::open().await;
    for minutes in [0, 1, 29, 58] {
        record(&site, "ann", NOW + minutes * MINUTE).await;
    }
    assert_eq!(count(&site, 0).await, (1, 1));
}

#[tokio::test]
async fn a_day_only_has_its_own_visits() {
    let site = Site::open().await;
    record(&site, "ann", NOW - DAY).await;
    record(&site, "ben", NOW - 1).await;
    record(&site, "ann", NOW).await;
    record(&site, "ann", NOW + 60 * MINUTE).await;
    assert_eq!(count(&site, NOW).await, (2, 1));
    assert_eq!(count(&site, 0).await, (4, 2));
}
