//! A5: every shipped scene loads through the same API into the same core
//! types, and neither omni-core nor omni-scene source mentions a scene name.
//! Owner: W3 scene. No render or simulation calls.

use std::path::{Path, PathBuf};

use omni_core::{Camera, EntityKind, Motion, World};
use omni_scene::{build_world, load, SceneDesc};

const SCENES: [&str; 3] = ["spatial-test", "courtyard", "bench-1000"];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn load_scene(name: &str) -> (SceneDesc, World) {
    let path = root().join(format!("assets/scenes/{name}.json"));
    let text = std::fs::read_to_string(&path).expect("scene readable");
    let scene = load(&text).unwrap_or_else(|e| panic!("{name}: {e}"));
    let world = build_world(&scene).unwrap_or_else(|e| panic!("{name}: {e}"));
    (scene, world)
}

#[test]
fn every_scene_builds_a_world_and_a_camera() {
    for name in SCENES {
        let (scene, world) = load_scene(name);
        assert_eq!(scene.name, name, "file name and scene name agree");
        assert_eq!(world.entities().len(), scene.entities.len(), "{name}");
        assert!(!world.entities().is_empty(), "{name}");
        Camera::new(scene.camera_desc()).unwrap_or_else(|e| panic!("{name}: {e}"));
        let bg = scene.background().unwrap();
        bg.validate(world.palette()).unwrap();
        let size = scene.frame_size();
        assert_eq!((size.width, size.height), (160, 90), "{name}");
    }
}

#[test]
fn courtyard_has_its_parts() {
    let (_, world) = load_scene("courtyard");
    let labels: Vec<&str> = world
        .entities()
        .iter()
        .filter_map(|e| e.label.as_deref())
        .collect();
    for prefix in ["wall-", "gate-", "tree-", "pillar-", "fountain-", "walker"] {
        assert!(
            labels.iter().any(|l| l.starts_with(prefix)),
            "missing {prefix}"
        );
    }
    let walker = world
        .entities()
        .iter()
        .find(|e| e.label.as_deref() == Some("walker"))
        .unwrap();
    let Motion::Waypoints { points, looped, .. } = &walker.motion else {
        panic!("walker uses waypoints");
    };
    assert!(*looped && points.len() >= 4);
    // The walker enters through the gate: under the lintel, between the posts.
    let lintel = world
        .entities()
        .iter()
        .find(|e| e.label.as_deref() == Some("gate-lintel"))
        .unwrap()
        .aabb;
    assert!(walker.aabb.max.z < lintel.min.z);
    assert!(walker.aabb.min.x > lintel.min.x + 1.0 && walker.aabb.max.x < lintel.max.x - 1.0);
    // Pillars at four different heights.
    let mut heights: Vec<f32> = world
        .entities()
        .iter()
        .filter(|e| e.label.as_deref().is_some_and(|l| l.starts_with("pillar-")))
        .map(|e| e.aabb.max.z)
        .collect();
    heights.dedup();
    assert_eq!(heights.len(), 4);
}

#[test]
fn courtyard_static_solids_do_not_overlap() {
    // Static solid boxes may touch but never interpenetrate, so the
    // simulation starts from a valid state.
    let (_, world) = load_scene("courtyard");
    let solids: Vec<_> = world
        .entities()
        .iter()
        .filter(|e| e.kind == EntityKind::Solid)
        .collect();
    for (i, a) in solids.iter().enumerate() {
        for b in &solids[i + 1..] {
            let (a, b) = (a.aabb, b.aabb);
            let overlap = a.min.cmplt(b.max - 1e-4).all() && b.min.cmplt(a.max - 1e-4).all();
            assert!(!overlap, "{a:?} overlaps {b:?}");
        }
    }
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("readable dir") {
        let path = entry.expect("dir entry").path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn library_sources_never_name_a_scene() {
    let mut files = Vec::new();
    for dir in ["crates/omni-core/src", "crates/omni-scene/src"] {
        rust_files(&root().join(dir), &mut files);
    }
    assert!(!files.is_empty());
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        for name in SCENES {
            assert!(
                !text.contains(name),
                "{} mentions scene {name:?}",
                file.display()
            );
        }
    }
}
