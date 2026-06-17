use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use std::process::Command as StdCommand;

fn init_git_repo() -> tempfile::TempDir {
    let tmp = tempfile::tempdir().unwrap();
    StdCommand::new("git")
        .args(["init"])
        .current_dir(tmp.path())
        .output()
        .unwrap();
    StdCommand::new("git")
        .args(["config", "user.email", "mb@example.com"])
        .current_dir(tmp.path())
        .output()
        .unwrap();
    StdCommand::new("git")
        .args(["config", "user.name", "mb"])
        .current_dir(tmp.path())
        .output()
        .unwrap();

    fs::write(tmp.path().join("sample.txt"), "line1\nline2\n").unwrap();
    StdCommand::new("git")
        .args(["add", "."])
        .current_dir(tmp.path())
        .output()
        .unwrap();
    StdCommand::new("git")
        .args(["commit", "-m", "init"])
        .current_dir(tmp.path())
        .output()
        .unwrap();

    fs::write(tmp.path().join("sample.txt"), "line1\nline2 changed\nline3\n").unwrap();
    tmp
}

#[test]
fn diff_name_only_lists_changed_files() {
    let tmp = init_git_repo();

    let mut cmd = Command::cargo_bin("mb").unwrap();
    cmd.args(["diff", "--name-only"])
        .current_dir(tmp.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("sample.txt"));
}

#[test]
fn diff_file_shows_patch() {
    let tmp = init_git_repo();

    let mut cmd = Command::cargo_bin("mb").unwrap();
    cmd.args(["diff", "sample.txt"])
        .current_dir(tmp.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("diff --git"))
        .stdout(predicate::str::contains("line2 changed"));
}
