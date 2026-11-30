//! End-to-end regression (A1, A2, A5, A7, A8). Owner: integrator.
//!
//! Scene text → `load` → `build_world` → `Simulation` (fixed ticks) →
//! `Camera` → `render` → `CharacterFrame`, all headless. Golden frames live in
//! `tests/golden/`; regenerate them only on purpose with
//! `OMNI_UPDATE_GOLDEN=1 cargo test -p omni-scene --test e2e_frames`.

use std::fmt::Write as _;
use std::path::PathBuf;

use omni_core::{
    render, Camera, Cell, CharacterFrame, Input, ObjectId, SimConfig, Simulation, Vec3, World,
};
use omni_scene::{build_world, load, SceneDesc, SceneError, MAX_SCENE_BYTES};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn scene_text(name: &str) -> String {
    std::fs::read_to_string(root().join(format!("assets/scenes/{name}.json")))
        .unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn background(scene: &SceneDesc, world: &World) -> Cell {
    let style = scene.background().expect("background");
    let pal = world.palette();
    Cell {
        glyph: style.glyph,
        fg: pal.get(style.fg).expect("bg fg index"),
        bg: pal.get(style.bg).expect("bg bg index"),
        depth: f32::INFINITY,
        object: None,
    }
}

/// Loads `name`, steps `ticks` fixed steps (every `Controlled` entity is
/// driven along +X), renders once with the scene camera.
fn run(name: &str, ticks: u32) -> CharacterFrame {
    let scene = load(&scene_text(name)).expect("load");
    let world = build_world(&scene).expect("build");
    let bg = background(&scene, &world);
    let mut sim = Simulation::new(world, SimConfig { seed: scene.seed });
    let controlled: Vec<ObjectId> = sim
        .world()
        .entities()
        .iter()
        .filter(|e| matches!(e.motion, omni_core::Motion::Controlled { .. }))
        .map(|e| e.id)
        .collect();
    for id in controlled {
        sim.set_input(
            id,
            Input {
                move_dir: Vec3::new(1.0, 0.0, 0.0),
            },
        )
        .expect("input");
    }
    for _ in 0..ticks {
        sim.step();
    }
    assert_eq!(sim.tick(), u64::from(ticks));
    let camera = Camera::new(scene.camera_desc()).expect("camera");
    let mut frame = CharacterFrame::new(scene.frame_size()).expect("frame");
    let stats = render(sim.world(), &camera, bg, &mut frame);
    assert!(stats.cells_hit > 0, "{name}: nothing visible");
    frame
}

/// Compact debug dump: glyph rows, fg/bg hex rows, object id rows (`-` for
/// empty), depth rows rounded to 1e-3 (`-` for empty).
fn debug_json(frame: &CharacterFrame) -> String {
    let size = frame.size();
    let w = size.width as usize;
    let mut glyphs = Vec::new();
    let mut fg = Vec::new();
    let mut bg = Vec::new();
    let mut ids = Vec::new();
    let mut depth = Vec::new();
    for row in frame.cells().chunks(w) {
        glyphs.push(row.iter().map(|c| c.glyph as char).collect::<String>());
        let hex = |f: &dyn Fn(&Cell) -> omni_core::Rgb| {
            let mut s = String::new();
            for c in row {
                let v = f(c);
                write!(s, "{:02x}{:02x}{:02x} ", v.r, v.g, v.b).unwrap();
            }
            s.trim_end().to_string()
        };
        fg.push(hex(&|c| c.fg));
        bg.push(hex(&|c| c.bg));
        ids.push(
            row.iter()
                .map(|c| c.object.map_or("-".to_string(), |o| o.0.to_string()))
                .collect::<Vec<_>>()
                .join(" "),
        );
        depth.push(
            row.iter()
                .map(|c| {
                    if c.depth.is_finite() {
                        format!("{:.3}", c.depth)
                    } else {
                        "-".to_string()
                    }
                })
                .collect::<Vec<_>>()
                .join(" "),
        );
    }
    let doc = serde_json::json!({
        "size": [size.width, size.height],
        "glyphs": glyphs, "fg": fg, "bg": bg, "object": ids, "depth": depth,
    });
    serde_json::to_string_pretty(&doc).unwrap() + "\n"
}

fn check_golden(file: &str, actual: &str) {
    let path = root().join("crates/omni-scene/tests/golden").join(file);
    if std::env::var_os("OMNI_UPDATE_GOLDEN").is_some() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, actual).unwrap();
        return;
    }
    let expected = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("missing golden {}: {e}", path.display()));
    assert!(
        expected == actual,
        "{file} differs from golden; inspect and regenerate deliberately"
    );
}

#[test]
fn golden_frames_match() {
    for name in ["spatial-test", "courtyard"] {
        for ticks in [0u32, 120] {
            let frame = run(name, ticks);
            check_golden(&format!("{name}-t{ticks}.txt"), &frame.to_text());
            check_golden(&format!("{name}-t{ticks}.debug.json"), &debug_json(&frame));
        }
    }
}

#[test]
fn same_inputs_give_identical_frames() {
    for name in ["spatial-test", "courtyard", "bench-1000"] {
        let a = run(name, 90);
        let b = run(name, 90);
        assert_eq!(a, b, "{name}");
        assert_eq!(a.to_text(), b.to_text(), "{name}");
    }
}

#[test]
fn serde_json_export_has_every_cell() {
    let frame = run("spatial-test", 0);
    let v = serde_json::to_value(&frame).expect("serialize");
    assert_eq!(v["cells"].as_array().unwrap().len(), frame.cells().len());
    let text = frame.to_text();
    assert_eq!(text.lines().count(), frame.size().height as usize);
    assert!(text
        .bytes()
        .all(|b| b == b'\n' || (0x20..=0x7E).contains(&b)));
}

#[test]
fn moving_entities_change_the_frame() {
    assert_ne!(run("spatial-test", 0), run("spatial-test", 120));
}

fn build(text: &str) -> Result<World, SceneError> {
    build_world(&load(text)?)
}

#[test]
fn invalid_inputs_are_errors_not_panics() {
    let good = scene_text("spatial-test");
    let cases: Vec<(&str, String)> = vec![
        ("empty", String::new()),
        ("garbage", "not json".into()),
        ("truncated", good[..good.len() / 2].to_string()),
        ("schema", good.replacen("\"omni-scene\"", "\"other\"", 1)),
        (
            "version",
            good.replacen("\"version\": 1", "\"version\": 9", 1),
        ),
        (
            "unknown material",
            good.replacen("\"material\": \"stone\"", "\"material\": \"nope\"", 1),
        ),
        (
            "overflow number",
            good.replacen("\"max\": [24, 24, 12]", "\"max\": [1e39, 24, 12]", 1),
        ),
        (
            "outside world",
            good.replacen("\"max\": [24, 24, 12]", "\"max\": [2, 2, 2]", 1),
        ),
        ("unknown field", good.replacen('{', "{ \"bogus\": 1,", 1)),
        ("too large", " ".repeat(MAX_SCENE_BYTES + 1)),
    ];
    for (what, text) in cases {
        assert_ne!(text, good, "{what}: case did not modify the scene");
        assert!(build(&text).is_err(), "{what}: accepted");
    }
    // Oversized frame request is rejected by the core.
    assert!(CharacterFrame::new(omni_core::GridSize::new(5000, 90)).is_err());
}
