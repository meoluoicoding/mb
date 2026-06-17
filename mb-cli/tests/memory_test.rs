use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn note_and_recall_round_trip() {
    let tmp = tempfile::tempdir().unwrap();

    let mut note = Command::cargo_bin("mb").unwrap();
    note.args(["note", "timeout bug near search root", "--category", "bug", "--root"])
        .arg(tmp.path())
        .assert()
        .success();

    let mut recall = Command::cargo_bin("mb").unwrap();
    recall
        .args(["recall", "timeout", "--root"])
        .arg(tmp.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("timeout bug near search root"));
}

#[test]
fn issue_json_includes_query() {
    let tmp = tempfile::tempdir().unwrap();

    let mut issue = Command::cargo_bin("mb").unwrap();
    issue
        .args(["issue", "timeout", "--json", "--root"])
        .arg(tmp.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("\"command\": \"issue\""))
        .stdout(predicate::str::contains("\"query\": \"timeout\""));
}
