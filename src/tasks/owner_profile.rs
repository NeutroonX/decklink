use loco_rs::prelude::*;

use crate::models::{owners, update_tables};

pub struct OwnerProfile;

#[async_trait]
impl Task for OwnerProfile {
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "owner:profile".to_string(),
            detail: r#"Set the title and the line under it: handle:"Name" tagline:"Text""#
                .to_string(),
        }
    }

    async fn run(&self, ctx: &AppContext, vars: &task::Vars) -> Result<()> {
        let handle = vars.cli_arg("handle").ok();
        let tagline = vars.cli_arg("tagline").ok();
        if handle.is_none() && tagline.is_none() {
            return Err(Error::string(
                r#"Say what to change: handle:"Name" tagline:"Text""#,
            ));
        }

        update_tables(&ctx.db).await?;
        let owner = owners::Model::the_owner(&ctx.db).await?;
        let owner = owner.set_profile(&ctx.db, handle, tagline).await?;
        println!("{}\n{}", owner.handle, owner.tagline);
        Ok(())
    }
}
