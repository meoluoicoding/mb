use assert_cmd::Command;

#[test]
fn slice_prints_range() {
    let mut cmd = Command::cargo_bin("mb").unwrap();
    cmd.args(["slice", "tests/fixtures/rust_project/src/main.rs", "--from", "2", "--to", "5"])
       .current_dir(env!("CARGO_MANIFEST_DIR"))
       .assert()
       .success();
}

#[test]
fn slice_json_output() {
    let mut cmd = Command::cargo_bin("mb").unwrap();
    cmd.args(["slice", "tests/fixtures/rust_project/src/main.rs", "--from", "2", "--to", "5", "--json"])
       .current_dir(env!("CARGO_MANIFEST_DIR"))
       .assert()
       .success();
}
