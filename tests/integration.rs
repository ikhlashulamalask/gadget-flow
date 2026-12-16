use assert_cmd::Command;

#[test]
fn test_no_args() {
    Command::cargo_bin("gadget_flow")
        .unwrap()
        .assert()
        .success();
}