//! Argument and input-error handling of the `omni-cli` binary.
//! End-to-end frames from real scenes are covered at integration.

use std::process::Command;

fn cli(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_omni-cli"))
        .args(args)
        .output()
        .expect("run omni-cli")
}

#[test]
fn help_exits_zero() {
    let out = cli(&["--help"]);
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("render") && text.contains("bench"));
}

#[test]
fn usage_errors_exit_two() {
    for args in [
        &[][..],
        &["draw"],
        &["render"],
        &["render", "s.json", "--format", "yaml"],
        &["bench", "s.json", "--grid", "0x0"],
    ] {
        let out = cli(args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(String::from_utf8_lossy(&out.stderr).contains("usage"));
    }
}

#[test]
fn missing_scene_is_a_clean_error() {
    for cmd in ["render", "bench"] {
        let out = cli(&[cmd, "/nonexistent/scene.json"]);
        assert_eq!(out.status.code(), Some(1), "{cmd}");
        assert!(String::from_utf8_lossy(&out.stderr).contains("/nonexistent/scene.json"));
    }
}

#[test]
fn oversized_scene_is_refused_before_reading() {
    let path = std::env::temp_dir().join(format!("omni-cli-huge-{}.json", std::process::id()));
    let f = std::fs::File::create(&path).unwrap();
    f.set_len(omni_scene::MAX_SCENE_BYTES as u64 + 1).unwrap();
    let out = cli(&["render", path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("scene limit"));
}
