use std::{
    io::Write,
    process::{Command, Output, Stdio},
};

use loco_rs::testing::prelude::init_test_db_creation;

use crate::support::Site;

/// Runs `decklink task ...` on that database, with `input` typed in.
fn task(database: &str, arguments: &[&str], input: &str) -> Output {
    let mut program = Command::new(env!("CARGO_BIN_EXE_decklink"))
        .arg("task")
        .args(arguments)
        .env("LOCO_ENV", "test")
        .env("DATABASE_URL", database)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = program.stdin.take().unwrap();
    // A command that refuses to run does not wait for its input.
    let _ = stdin.write_all(input.as_bytes());
    drop(stdin);
    program.wait_with_output().unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[tokio::test]
async fn a_new_password_from_the_terminal_opens_the_console() {
    let site = Site::open().await;
    let database = &site.ctx.config.database.uri;
    let done = task(
        database,
        &["owner:password"],
        "a throwaway password\r\nnot read\n",
    );
    assert!(done.status.success(), "{}", text(&done.stderr));

    let form = [("password", "a throwaway password")];
    let answer = site.browser.post("/console/login").form(&form).await;
    answer.assert_header("location", "/console");
}

#[tokio::test]
async fn a_short_password_from_the_terminal_is_refused() {
    let site = Site::open().await;
    let refused = task(
        &site.ctx.config.database.uri,
        &["owner:password"],
        "too short\n",
    );
    assert!(!refused.status.success());
    assert!(text(&refused.stderr).contains("Use at least 10 characters."));
    assert_eq!(site.owner().await.password_hash, None);
}

#[tokio::test]
async fn the_profile_is_set_from_the_terminal() {
    let site = Site::open().await;
    let arguments = [
        "owner:profile",
        "handle:Vee",
        "tagline:One line, two: parts",
        "badge://Vee",
        "intro_title:Who is this",
        "note:NOTE // By hand.",
    ];
    let done = task(&site.ctx.config.database.uri, &arguments, "");
    assert!(done.status.success(), "{}", text(&done.stderr));
    let owner = site.owner().await;
    assert_eq!(owner.handle, "Vee");
    assert_eq!(owner.tagline, "One line, two: parts");
    assert_eq!(owner.badge, "//Vee");
    assert_eq!(owner.intro_title, "Who is this");
    assert_eq!(owner.note, "NOTE // By hand.");
}

#[tokio::test]
async fn the_profile_command_asks_for_something_to_change() {
    let site = Site::open().await;
    let refused = task(&site.ctx.config.database.uri, &["owner:profile"], "");
    assert!(!refused.status.success());
    assert!(text(&refused.stderr).contains("Say what to change"));
}

#[tokio::test]
async fn the_profile_command_names_a_word_it_does_not_know() {
    let site = Site::open().await;
    let arguments = ["owner:profile", "tag:Hello"];
    let refused = task(&site.ctx.config.database.uri, &arguments, "");
    assert!(!refused.status.success());
    assert!(text(&refused.stderr).contains("There is no tag."));
}

/// On a new server the owner may set the password before the server has ever started.
#[test]
fn a_command_can_be_the_first_thing_to_run() {
    let database = init_test_db_creation("sqlite://decklink_test.sqlite?mode=rwc").unwrap();
    let done = task(
        database.get_connection_str(),
        &["owner:profile", "handle:Vee"],
        "",
    );
    assert!(done.status.success(), "{}", text(&done.stderr));
    assert!(text(&done.stdout).contains("Vee"));
}
