// Integration test: real mise user-space install. Run with `--ignored` inside the container only.
use std::process::Command;

fn mise(args: &[&str]) -> (i32, String, String) {
    let o = Command::new("mise").args(args).output().expect("mise runs");
    (o.status.code().unwrap_or(-1), String::from_utf8_lossy(&o.stdout).into(), String::from_utf8_lossy(&o.stderr).into())
}

#[test]
#[ignore]
fn mise_can_install_and_remove_a_tool_userspace() {
    // Use a tiny, fast tool to keep the test quick. `jq` is available via mise's aqua/asdf backends.
    let (code, _o, _e) = mise(&["--version"]);
    assert_eq!(code, 0, "mise must be installed in the container");

    let (ic, _io, ie) = mise(&["install", "jq@latest"]);
    assert_eq!(ic, 0, "mise install jq failed: {ie}");

    let (uc, uo, _ue) = mise(&["use", "-g", "jq@latest"]);
    assert_eq!(uc, 0);
    assert!(!uo.is_empty() || uc == 0);

    // verify present
    let (wc, wo, _we) = mise(&["which", "jq"]);
    assert_eq!(wc, 0, "jq should resolve via mise: {wo}");

    // cleanup
    let (rc, _ro, _re) = mise(&["uninstall", "jq"]);
    assert_eq!(rc, 0, "cleanup uninstall should succeed");
}
