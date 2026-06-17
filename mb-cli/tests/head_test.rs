use assert_cmd::Command;

#[test]
fn head_prints_first_lines() {
    let mut cmd = Command::cargo_bin("mb").unwrap();
    cmd.args(["head", "tests/fixtures/rust_project/src/main.rs", "-n", "3"])
       .current_dir(env!("CARGO_MANIFEST_DIR"))
       .assert()
       .success();
}

#[test]
fn head_json_output() {
    let mut cmd = Command::cargo_bin("mb").unwrap();
    cmd.args(["head", "tests/fixtures/rust_project/src/main.rs", "-n", "3", "--json"])
       .current_dir(env!("CARGO_MANIFEST_DIR"))
       .assert()
       .success();
}

#[test]
fn head_past_eof() {
    let mut cmd = Command::cargo_bin("mb").unwrap();
    cmd.args(["head", "tests/fixtures/rust_project/src/main.rs", "-n", "9999"])
       .current_dir(env!("CARGO_MANIFEST_DIR"))
       .assert()
       .success();
}
