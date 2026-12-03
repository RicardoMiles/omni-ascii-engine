//! `load_path` resolves `uses` against the scene file's directory, not the
//! process cwd (packaged apps copy `assets/` with relative paths kept).
//! Own test binary: it changes the process cwd. Owner: content worker.

use std::path::PathBuf;

#[test]
fn shipped_v2_scenes_load_from_another_cwd() {
    let scenes = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets/scenes")
        .canonicalize()
        .unwrap();
    // A copy of the tree elsewhere, as an app bundle would hold it.
    let root = std::env::temp_dir().join(format!("omni-cwd-{}", std::process::id()));
    let copy = |from: &std::path::Path, to: &std::path::Path| {
        std::fs::create_dir_all(to).unwrap();
        for e in std::fs::read_dir(from).unwrap() {
            let p = e.unwrap().path();
            if p.extension().and_then(|x| x.to_str()) == Some("json") {
                std::fs::copy(&p, to.join(p.file_name().unwrap())).unwrap();
            }
        }
    };
    copy(&scenes, &root.join("assets/scenes"));
    copy(&scenes.join("../models"), &root.join("assets/models"));

    let elsewhere = std::env::temp_dir();
    std::env::set_current_dir(&elsewhere).unwrap();
    let mut v2 = 0;
    for e in std::fs::read_dir(root.join("assets/scenes")).unwrap() {
        let p = e.unwrap().path();
        let loaded = omni_scene::load_path(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
        if !loaded.desc.uses.is_empty() {
            v2 += 1;
        }
    }
    assert!(v2 >= 1, "no shipped scene uses an asset library");
    std::fs::remove_dir_all(&root).ok();
}
