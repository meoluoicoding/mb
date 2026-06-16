use assert_cmd::Command;

#[test]
fn count_single_file() {
    let mut cmd = Command::cargo_bin("mb").unwrap();
    cmd.args(["count", "tests/fixtures/rust_project/src/main.rs"])
       .current_dir(env!("CARGO_MANIFEST_DIR"))
       .assert()
       .success();
}

#[test]
fn count_with_glob() {
    let mut cmd = Command::cargo_bin("mb").unwrap();
    cmd.args(["count", "--glob", "tests/fixtures/**/*.rs"])
       .current_dir(env!("CARGO_MANIFEST_DIR"))
       .assert()
       .success();
}

#[test]
fn count_chars() {
    let mut cmd = Command::cargo_bin("mb").unwrap();
    cmd.args(["count", "tests/fixtures/rust_project/src/main.rs", "--chars"])
       .current_dir(env!("CARGO_MANIFEST_DIR"))
       .assert()
       .success();
}
