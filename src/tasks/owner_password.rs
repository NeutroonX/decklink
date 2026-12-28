use std::io::{IsTerminal, stdin};

use loco_rs::prelude::*;

use crate::models::{owners, update_tables};

pub struct OwnerPassword;

#[async_trait]
impl Task for OwnerPassword {
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "owner:password".to_string(),
            detail: "Set the password for the console".to_string(),
        }
    }

    async fn run(&self, ctx: &AppContext, _vars: &task::Vars) -> Result<()> {
        update_tables(&ctx.db).await?;
        let password = ask()?;
        let owner = owners::Model::the_owner(&ctx.db).await?;
        owner.set_password(&ctx.db, &password).await?;
        println!("The password is set. Every browser that was logged in is logged out.");
        Ok(())
    }
}

/// Asks twice and shows nothing. A script sends the password as one line instead.
fn ask() -> Result<String> {
    if !stdin().is_terminal() {
        let mut line = String::new();
        stdin().read_line(&mut line)?;
        return Ok(line.trim_end_matches(['\r', '\n']).to_string());
    }
    let password = rpassword::prompt_password("New password: ")?;
    if rpassword::prompt_password("The same again: ")? == password {
        Ok(password)
    } else {
        Err(Error::string(
            "The two passwords are different. Nothing was changed.",
        ))
    }
}
