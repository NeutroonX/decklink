//! The example links of a new deck.

use loco_rs::{Result, app::AppContext};

use crate::models::{
    links::{Model, NewLink},
    update_tables,
};

/// Name, symbol, label and address.
const EXAMPLES: [[&str; 4]; 3] = [
    [
        "Instagram",
        "camera",
        "Photos",
        "https://www.instagram.com/",
    ],
    ["Reddit", "robot", "Threads", "https://www.reddit.com/"],
    ["Goodreads", "book", "Books", "https://www.goodreads.com/"],
];

/// Fills an empty deck. A deck that has links belongs to its owner and stays as it is.
pub async fn add_examples(ctx: &AppContext) -> Result<()> {
    update_tables(&ctx.db).await?;
    if !Model::deck(&ctx.db).await?.is_empty() {
        tracing::info!("the deck already has links, no examples added");
        return Ok(());
    }
    for [name, symbol, label, url] in EXAMPLES.map(|example| example.map(str::to_string)) {
        let example = NewLink {
            name,
            url,
            label,
            symbol,
        };
        Model::add(&ctx.db, example).await?;
    }
    Ok(())
}
