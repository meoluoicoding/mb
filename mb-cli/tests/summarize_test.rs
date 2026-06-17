use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn summarize_project_text_output() {
    let mut cmd = Command::cargo_bin("mb").unwrap();
    cmd.args(["summarize"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .assert()
        .success()
        .stdout(predicate::str::contains("Project summary:"));
}

#[test]
fn summarize_file_json_output() {
    let mut cmd = Command::cargo_bin("mb").unwrap();
    cmd.args(["summarize", "src/main.rs", "--json"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .assert()
        .success()
        .stdout(predicate::str::contains("\"mode\": \"file\""))
        .stdout(predicate::str::contains("\"path\": \"src/main.rs\""));
}
