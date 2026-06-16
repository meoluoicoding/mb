use assert_cmd::Command;

#[test]
fn context_text_output() {
    let mut cmd = Command::cargo_bin("mb").unwrap();
    cmd.args(["context"])
       .current_dir(env!("CARGO_MANIFEST_DIR"))
       .assert()
       .success();
}

#[test]
fn context_json_output() {
    let mut cmd = Command::cargo_bin("mb").unwrap();
    cmd.args(["context", "--json"])
       .current_dir(env!("CARGO_MANIFEST_DIR"))
       .assert()
       .success();
}

#[test]
fn ai_alias_works() {
    let mut cmd = Command::cargo_bin("mb").unwrap();
    cmd.args(["ai"])
       .current_dir(env!("CARGO_MANIFEST_DIR"))
       .assert()
       .success();
}
