use std::process::ExitCode;

use decklink::app::App;
use loco_rs::cli;
use migration::Migrator;

#[tokio::main]
async fn main() -> ExitCode {
    match Box::pin(cli::main::<App, Migrator>()).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
