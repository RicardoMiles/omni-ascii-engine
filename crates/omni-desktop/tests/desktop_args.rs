//! Argument handling of the `omni-desktop` binary (no window is opened).

use std::process::Command;

fn desktop(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_omni-desktop"))
        .args(args)
        .output()
        .expect("run omni-desktop")
}

#[test]
fn help_exits_zero() {
    let out = desktop(&["--help"]);
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("--dump-png"));
}

#[test]
fn bad_arguments_exit_two() {
    for args in [&[][..], &["--bogus"], &["a.json", "--after-frames", "2"]] {
        let out = desktop(args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(String::from_utf8_lossy(&out.stderr).contains("usage"));
    }
}

#[test]
fn missing_scene_fails_before_any_window() {
    let out = desktop(&["/nonexistent/scene.json"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("/nonexistent/scene.json"));
}
