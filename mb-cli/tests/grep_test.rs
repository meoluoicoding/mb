use assert_cmd::Command;

#[test]
fn grep_basic() {
    let mut cmd = Command::cargo_bin("mb").unwrap();
    cmd.args(["grep", "fn main"])
       .current_dir(env!("CARGO_MANIFEST_DIR"))
       .assert()
       .success();
}

#[test]
fn grep_json() {
    let mut cmd = Command::cargo_bin("mb").unwrap();
    cmd.args(["grep", "fn main", "--json"])
       .current_dir(env!("CARGO_MANIFEST_DIR"))
       .assert()
       .success();
}

#[test]
fn grep_no_matches() {
    let mut cmd = Command::cargo_bin("mb").unwrap();
    cmd.args(["grep", "XYZZY_NONEXISTENT_12345", "tests/fixtures/rust_project/src/main.rs"])
       .current_dir(env!("CARGO_MANIFEST_DIR"))
       .assert()
       .failure();
}

#[test]
fn grep_files_with_matches() {
    let mut cmd = Command::cargo_bin("mb").unwrap();
    cmd.args(["grep", "fn main", "--files-with-matches"])
       .current_dir(env!("CARGO_MANIFEST_DIR"))
       .assert()
       .success();
}

#[test]
fn grep_count() {
    let mut cmd = Command::cargo_bin("mb").unwrap();
    cmd.args(["grep", "fn main", "--count"])
       .current_dir(env!("CARGO_MANIFEST_DIR"))
       .assert()
       .success();
}
