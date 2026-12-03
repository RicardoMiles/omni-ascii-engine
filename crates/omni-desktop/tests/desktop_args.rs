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

fn png_size(bytes: &[u8]) -> (u32, u32) {
    let be = |i: usize| u32::from_be_bytes(bytes[i..i + 4].try_into().unwrap());
    (be(16), be(20))
}

#[test]
fn dump_sequence_is_headless_and_reproducible() {
    let scene = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/scenes/spatial-test.json"
    );
    let base = std::env::temp_dir().join(format!("omni-desktop-seq-{}", std::process::id()));
    let run = |name: &str| {
        let dir = base.join(name);
        let out = desktop(&[
            scene,
            "--dump-sequence",
            dir.to_str().unwrap(),
            "--frames",
            "6",
            "--every",
            "2",
            "--font-px",
            "8",
            "--window-size",
            "1000x700",
            "--input-script",
            "pan 3,1; wait 2; zoom 1.5",
        ]);
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        dir
    };
    let (a, b) = (run("a"), run("b"));
    let read = |p: std::path::PathBuf| std::fs::read(&p).unwrap_or_else(|e| panic!("{p:?}: {e}"));
    for n in [1, 3, 5] {
        for ext in ["png", "txt"] {
            let f = format!("frame_{n:06}.{ext}");
            assert_eq!(
                read(a.join(&f)),
                read(b.join(&f)),
                "{f} differs between runs"
            );
        }
        assert_eq!(
            png_size(&read(a.join(format!("frame_{n:06}.png")))),
            (1000, 700)
        );
    }
    assert!(
        !a.join("frame_000002.png").exists(),
        "--every 2 skips frame 2"
    );
    let t1 = String::from_utf8(read(a.join("frame_000001.txt"))).unwrap();
    let t5 = String::from_utf8(read(a.join("frame_000005.txt"))).unwrap();
    assert_ne!(t1, t5, "zoom on frame 3 changes the frame");
    let manifest = String::from_utf8(read(a.join("sequence.json"))).unwrap();
    assert!(manifest.contains("\"surface_px\":[1000,700]"), "{manifest}");
    assert!(manifest.contains("\"frames\":6"), "{manifest}");
    std::fs::remove_dir_all(&base).ok();
}

#[test]
fn missing_uses_library_is_reported_not_a_panic() {
    let scene = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/v2-uses/scenes/missing-lib.json"
    );
    let dir = std::env::temp_dir().join(format!("omni-desktop-uses-{}", std::process::id()));
    let out = desktop(&[
        scene,
        "--dump-sequence",
        dir.to_str().unwrap(),
        "--frames",
        "1",
    ]);
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{err}");
    assert!(err.contains("missing-lib.json"), "{err}");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
#[ignore = "needs the v2 world builder (omni-scene visual.rs is todo!() until wt/vq-content lands)"]
fn v2_scene_with_uses_library_renders_headless() {
    let scene = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/v2-uses/scenes/lantern.json"
    );
    let dir = std::env::temp_dir().join(format!("omni-desktop-v2-{}", std::process::id()));
    let out = desktop(&[
        scene,
        "--dump-sequence",
        dir.to_str().unwrap(),
        "--frames",
        "1",
    ]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    std::fs::remove_dir_all(&dir).ok();
}
