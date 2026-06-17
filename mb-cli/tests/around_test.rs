use assert_cmd::Command;

#[test]
fn around_text_output() {
    let mut cmd = Command::cargo_bin("mb").unwrap();
    cmd.args(["around", "tests/fixtures/rust_project/src/main.rs", "--line", "5", "--context", "3"])
       .current_dir(env!("CARGO_MANIFEST_DIR"))
       .assert()
       .success();
}

#[test]
fn around_json_output() {
    let mut cmd = Command::cargo_bin("mb").unwrap();
    cmd.args(["around", "tests/fixtures/rust_project/src/main.rs", "--line", "5", "--context", "3", "--json"])
       .current_dir(env!("CARGO_MANIFEST_DIR"))
       .assert()
       .success();
}
