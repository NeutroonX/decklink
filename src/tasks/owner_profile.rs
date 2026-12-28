use loco_rs::prelude::*;

use crate::models::{
    owners::{self, PageChanges},
    update_tables,
};

const NAMES: [&str; 6] = [
    "handle",
    "tagline",
    "badge",
    "intro_title",
    "intro_text",
    "note",
];

pub struct OwnerProfile;

/// How the command is used, for the list of commands and for whoever got it wrong.
fn usage() -> String {
    NAMES.map(|name| format!(r#"{name}:"Text""#)).join(" ")
}

#[async_trait]
impl Task for OwnerProfile {
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "owner:profile".to_string(),
            detail: format!("Set words on the page: {}", usage()),
        }
    }

    async fn run(&self, ctx: &AppContext, vars: &task::Vars) -> Result<()> {
        let words = &vars.cli;
        if words.is_empty() {
            return Err(Error::string(&format!("Say what to change: {}", usage())));
        }
        if let Some(name) = words.keys().find(|name| !NAMES.contains(&name.as_str())) {
            let problem = format!("There is no {name}. Use: {}", usage());
            return Err(Error::string(&problem));
        }
        let word = |name| words.get(name).cloned();
        let changes = PageChanges {
            handle: word("handle"),
            tagline: word("tagline"),
            badge: word("badge"),
            intro_title: word("intro_title"),
            intro_text: word("intro_text"),
            note: word("note"),
            hero: None,
            theme: None,
        };

        update_tables(&ctx.db).await?;
        let owner = owners::Model::the_owner(&ctx.db).await?;
        owner.change_page(&ctx.db, &changes).await?;
        for (name, word) in words {
            println!("{name}: {}", word.trim());
        }
        Ok(())
    }
}
