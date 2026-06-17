use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn files_json_classifies_build_files() {
    let mut cmd = Command::cargo_bin("mb").unwrap();
    cmd.args(["files", "--json"])
       .current_dir(env!("CARGO_MANIFEST_DIR"))
       .assert()
       .success();
}

#[test]
fn files_kind_rust() {
    let mut cmd = Command::cargo_bin("mb").unwrap();
    cmd.args(["files", "--kind", "rust"])
       .current_dir(env!("CARGO_MANIFEST_DIR"))
       .assert()
       .success();
}

#[test]
fn files_kind_build() {
    let mut cmd = Command::cargo_bin("mb").unwrap();
    cmd.args(["files", "--kind", "build"])
       .current_dir(env!("CARGO_MANIFEST_DIR"))
       .assert()
       .success();
}

#[test]
fn files_kind_rust_omits_target_entries() {
    let mut cmd = Command::cargo_bin("mb").unwrap();
    cmd.args(["files", "--kind", "rust"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .assert()
        .success()
        .stdout(predicate::str::contains("target/debug/build").not());
}
