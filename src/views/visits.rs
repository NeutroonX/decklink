use serde::Serialize;

use crate::models::visits::Count;

/// How many came to the page, for the arrange screen.
#[derive(Debug, Serialize)]
pub struct Visits {
    pub today: Count,
    pub all: Count,
}
