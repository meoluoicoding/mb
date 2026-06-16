use assert_cmd::Command;

#[test]
fn diagnose_cargo_json() {
    let mut cmd = Command::cargo_bin("mb").unwrap();
    cmd.args(["diagnose", "tests/fixtures/logs/cargo_check.jsonl"])
       .current_dir(env!("CARGO_MANIFEST_DIR"))
       .assert()
       .code(4);
}

#[test]
fn diagnose_json_output() {
    let mut cmd = Command::cargo_bin("mb").unwrap();
    cmd.args(["diagnose", "tests/fixtures/logs/cargo_check.jsonl", "--json"])
       .current_dir(env!("CARGO_MANIFEST_DIR"))
       .assert()
       .code(4);
}
