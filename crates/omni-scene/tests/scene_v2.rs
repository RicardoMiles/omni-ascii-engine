//! Scene schema v2: version gating, v2 → core visual content, name
//! resolution across asset libraries, `load_path`, and the walk pose the
//! simulation drives. Owner: content worker (wt/vq-content).

use std::path::{Path, PathBuf};

use omni_core::{
    Anchor, LightId, ObjectId, PartRole, Pattern, Rgb, Shape, SimConfig, Simulation, Vec3, VisualId,
};
use omni_scene::{build_world, build_world_with_assets, load, load_assets, load_path, SceneError};
use serde_json::{json, Value};

fn v1_base() -> Value {
    json!({
        "schema": "omni-scene",
        "version": 1,
        "name": "v2-test",
        "world": { "min": [-10, -10, -1], "max": [10, 10, 6] },
        "palette": ["#000000", "#ffffff"],
        "materials": [
            { "id": "m", "top": { "glyph": "#", "fg": 1, "bg": 0 },
              "side_x": { "glyph": "|", "fg": 1, "bg": 0 },
              "side_y": { "glyph": "-", "fg": 1, "bg": 0 } }
        ],
        "entities": [
            { "id": "block", "material": "m", "min": [1, 1, 0], "max": [2, 2, 1] }
        ]
    })
}

/// A v2 scene with inline surfaces, a carved asset, a rigged walker on a
/// waypoint path, a light and ambient.
fn v2_base() -> Value {
    let mut v = v1_base();
    v["version"] = json!(2);
    v["surfaces"] = json!([
        { "id": "stone", "ramp": ".:=#", "dark": "#101010", "lit": "#a0a0a0",
          "pattern": { "type": "bricks", "width": 0.5, "height": 0.25 }, "anchor": "world" },
        { "id": "cloth", "ramp": ".-=", "dark": "#200000", "lit": "#c04030",
          "pattern": { "type": "rows", "period": 0.1 }, "seed": 7, "feature": 0.3,
          "variation": 0.8 },
        { "id": "glow", "ramp": "o@", "dark": "#402000", "lit": "#ffc070", "emissive": 1.0,
          "bg": "#100800" }
    ]);
    v["assets"] = json!([
        { "id": "arch", "parts": [
            { "shape": { "type": "box", "half": [1, 0.2, 1] }, "surface": "stone",
              "offset": [0, 0, 1] },
            { "shape": { "type": "cylinder", "radius": 0.4, "half_height": 0.3 },
              "surface": "glow", "offset": [0, 0, 1], "rotation_deg": [90, 0, 0],
              "role": "carve" }
        ]},
        { "id": "walker", "parts": [
            { "name": "body", "shape": { "type": "ellipsoid", "radii": [0.2, 0.2, 0.5] },
              "surface": "cloth", "offset": [0, 0, 1.2] },
            { "name": "leg_l", "shape": { "type": "cylinder", "radius": 0.06, "half_height": 0.35 },
              "surface": "cloth", "offset": [0, 0.1, 0.35] },
            { "name": "leg_r", "shape": { "type": "cylinder", "radius": 0.06, "half_height": 0.35 },
              "surface": "cloth", "offset": [0, -0.1, 0.35] }
        ], "walk": { "stride": 1.2, "bob": 0.03, "joints": [
            { "parts": ["leg_l"], "pivot": [0, 0.1, 0.7], "axis": [0, 1, 0], "amplitude_deg": 25 },
            { "parts": ["leg_r"], "pivot": [0, -0.1, 0.7], "axis": [0, 1, 0],
              "amplitude_deg": 25, "phase": 0.5 }
        ]}}
    ]);
    v["entities"] = json!([
        { "id": "gate", "material": "m", "min": [-4, 0, 0], "max": [-2, 0.4, 2],
          "visual": { "asset": "arch" } },
        { "id": "hero", "material": "m", "min": [0, -5, 0], "max": [0.5, -4.5, 1.8],
          "motion": { "type": "waypoints", "points": [[0, 4, 0]], "speed": 1.5 },
          "visual": { "asset": "walker", "yaw_deg": 30 } }
    ]);
    v["lights"] = json!([
        { "id": "lamp", "pos": [0, 0, 3], "color": "#ffb060", "intensity": 2, "radius": 6 },
        { "pos": [3, 3, 3], "color": "#ffffff", "intensity": 1, "radius": 4,
          "shadows": false, "enabled": false }
    ]);
    v["ambient"] = json!({ "color": "#4060a0", "intensity": 0.3 });
    v
}

fn build(v: &Value) -> Result<omni_core::World, SceneError> {
    build_world(&load(&v.to_string())?)
}

fn scenes_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/scenes")
}

#[test]
fn v1_file_using_any_v2_field_needs_v2() {
    let cases: [(&str, Value); 5] = [
        ("uses", json!(["../models/x.json"])),
        ("surfaces", v2_base()["surfaces"].clone()),
        ("assets", v2_base()["assets"].clone()),
        ("lights", v2_base()["lights"].clone()),
        ("ambient", v2_base()["ambient"].clone()),
    ];
    for (field, value) in cases {
        let mut v = v1_base();
        v[field] = value;
        assert_eq!(
            load(&v.to_string()),
            Err(SceneError::NeedsV2(field)),
            "{field}"
        );
    }
    let mut v = v1_base();
    v["entities"][0]["visual"] = json!({ "asset": "arch" });
    assert_eq!(
        load(&v.to_string()),
        Err(SceneError::NeedsV2("entities[].visual"))
    );
}

#[test]
fn v1_scenes_build_the_round_one_world_through_every_entry_point() {
    for name in ["spatial-test.json", "courtyard.json", "bench-1000.json"] {
        let path = scenes_dir().join(name);
        let text = std::fs::read_to_string(&path).unwrap();
        let desc = load(&text).unwrap();
        assert_eq!(desc.version, 1, "{name}");
        let round1 = build_world(&desc).unwrap();
        let via_libs = build_world_with_assets(&desc, &[]).unwrap();
        let via_path = load_path(&path).unwrap().world;
        for w in [&via_libs, &via_path] {
            assert_eq!(format!("{w:?}"), format!("{round1:?}"), "{name}");
            assert!(w.visuals().is_empty() && w.lights().is_empty());
            assert!(w.surface_materials().is_empty());
        }
    }
}

#[test]
fn v2_content_maps_to_core_types() {
    let w = build(&v2_base()).unwrap();
    assert_eq!(w.surface_materials().len(), 3);
    let stone = &w.surface_materials()[0];
    assert_eq!(stone.ramp, b".:=#");
    assert_eq!(
        stone.pattern,
        Pattern::Bricks {
            width: 0.5,
            height: 0.25
        }
    );
    assert_eq!(stone.anchor, Anchor::World);
    assert_eq!((stone.feature, stone.variation, stone.seed), (1.0, 0.5, 0));
    assert_eq!(stone.bg, Rgb::new(0, 0, 0));
    assert_eq!(stone.emissive, 0.0);
    let cloth = &w.surface_materials()[1];
    assert_eq!((cloth.seed, cloth.feature, cloth.variation), (7, 0.3, 0.8));
    assert_eq!(cloth.anchor, Anchor::Object);
    let glow = &w.surface_materials()[2];
    assert_eq!((glow.emissive, glow.bg), (1.0, Rgb::new(16, 8, 0)));

    let arch = &w.visuals()[0];
    assert_eq!(arch.parts().len(), 2);
    assert_eq!(arch.parts()[1].role, PartRole::Carve);
    assert!(arch.walk().is_none());
    // rotation_deg [90, 0, 0]: the cylinder axis (+Z) turns to -Y.
    let axis = arch.parts()[1].rotation * Vec3::Z;
    assert!((axis - Vec3::NEG_Y).length() < 1e-5, "{axis}");
    assert!(matches!(arch.parts()[1].shape, Shape::Cylinder { .. }));

    let walker = &w.visuals()[1];
    let walk = walker.walk().unwrap();
    assert_eq!(walk.joints.len(), 2);
    assert_eq!(walk.joints[0].parts, vec![1]);
    assert_eq!(walk.joints[1].parts, vec![2]);
    assert!((walk.joints[0].amplitude - 25f32.to_radians()).abs() < 1e-6);
    assert_eq!(walk.joints[1].phase, 0.5);

    let gate = w.visual(ObjectId(0)).unwrap();
    assert_eq!((gate.asset, gate.yaw), (VisualId(0), 0.0));
    let hero = w.visual(ObjectId(1)).unwrap();
    assert_eq!(hero.asset, VisualId(1));
    assert!((hero.yaw - 30f32.to_radians()).abs() < 1e-6);
    assert_eq!(w.pose(ObjectId(1)).unwrap().rotations.len(), 2);

    assert_eq!(w.lights().len(), 2);
    let lamp = w.lights()[0];
    assert_eq!(lamp.color, Rgb::new(0xff, 0xb0, 0x60));
    assert!(lamp.shadows && lamp.enabled);
    assert!(!w.lights()[1].shadows && !w.lights()[1].enabled);
    assert_eq!(w.ambient().color, Rgb::new(0x40, 0x60, 0xa0));
    assert_eq!(w.ambient().intensity, 0.3);
}

#[test]
fn compound_euler_rotation_is_intrinsic_xyz() {
    let mut v = v2_base();
    v["assets"][0]["parts"][1]["rotation_deg"] = json!([90, 90, 0]);
    let w = build(&v).unwrap();
    let q = w.visuals()[0].parts()[1].rotation;
    // Rx(90)·Ry(90): +Z → (Ry) +X → (Rx) +X.
    assert!((q * Vec3::Z - Vec3::X).length() < 1e-5);
    // +X → (Ry) -Z → (Rx) +Y.
    assert!((q * Vec3::X - Vec3::Y).length() < 1e-5);
    assert!((q.length() - 1.0).abs() < 1e-5);
}

#[test]
fn bad_v2_references_and_syntax_are_errors() {
    type Edit = fn(&mut Value);
    let cases: [(Edit, &str); 10] = [
        (
            |v| v["assets"][0]["parts"][0]["surface"] = json!("nope"),
            "unknown surface",
        ),
        (
            |v| v["entities"][0]["visual"]["asset"] = json!("nope"),
            "unknown asset",
        ),
        (
            |v| v["assets"][1]["walk"]["joints"][0]["parts"] = json!(["arm"]),
            "unknown part",
        ),
        (
            |v| v["surfaces"][1]["id"] = json!("stone"),
            "duplicate surface",
        ),
        (|v| v["assets"][1]["id"] = json!("arch"), "duplicate asset"),
        (
            |v| v["assets"][1]["parts"][2]["name"] = json!("leg_l"),
            "duplicate part",
        ),
        (|v| v["surfaces"][0]["ramp"] = json!(""), "empty ramp"),
        (
            |v| v["surfaces"][0]["ramp"] = json!("ab\u{e9}"),
            "non-ascii ramp",
        ),
        (|v| v["lights"][0]["color"] = json!("orange"), "bad colour"),
        (|v| v["ambient"]["color"] = json!("#12345"), "bad ambient"),
    ];
    for (edit, what) in cases {
        let mut v = v2_base();
        edit(&mut v);
        let e = build(&v).expect_err(what);
        let ok = match what {
            w if w.starts_with("unknown") => matches!(e, SceneError::UnknownRef { .. }),
            w if w.starts_with("duplicate") => matches!(e, SceneError::DuplicateId(_)),
            w if w.ends_with("ramp") => matches!(e, SceneError::BadGlyph(_)),
            _ => matches!(e, SceneError::BadColor(_)),
        };
        assert!(ok, "{what}: {e:?}");
    }
}

#[test]
fn core_rejects_bad_v2_numbers_with_context() {
    type Edit = fn(&mut Value);
    let cases: [Edit; 6] = [
        |v| v["surfaces"][0]["variation"] = json!(2.0),
        |v| v["surfaces"][2]["emissive"] = json!(-1.0),
        |v| v["assets"][0]["parts"][0]["shape"]["half"] = json!([0, 1, 1]),
        |v| v["assets"][1]["walk"]["stride"] = json!(0),
        |v| v["lights"][0]["radius"] = json!(0),
        |v| v["ambient"]["intensity"] = json!(99),
    ];
    for edit in cases {
        let mut v = v2_base();
        edit(&mut v);
        match build(&v) {
            Err(SceneError::Core { context, .. }) => assert!(!context.is_empty()),
            other => panic!("expected Core error, got {other:?}"),
        }
    }
    let mut v = v2_base();
    let lights: Vec<Value> = (0..=omni_core::MAX_LIGHTS)
        .map(|_| v["lights"][1].clone())
        .collect();
    v["lights"] = json!(lights);
    assert!(matches!(build(&v), Err(SceneError::Core { .. })));
}

#[test]
fn v2_scene_without_visual_content_is_the_v1_world() {
    let mut v = v1_base();
    let w1 = build(&v).unwrap();
    v["version"] = json!(2);
    let w2 = build(&v).unwrap();
    assert_eq!(format!("{w1:?}"), format!("{w2:?}"));
}

/// Writes `files` (relative path → JSON) under a fresh temp directory.
fn temp_tree(tag: &str, files: &[(&str, Value)]) -> PathBuf {
    let root = std::env::temp_dir().join(format!(
        "omni-scene-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    for (rel, value) in files {
        let p = root.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, value.to_string()).unwrap();
    }
    root
}

/// Library with the inline surfaces/assets of [`v2_base`]; scene that uses it.
fn split_scene() -> (Value, Value) {
    let mut scene = v2_base();
    let lib = json!({
        "schema": "omni-assets", "version": 1,
        "surfaces": scene["surfaces"].take(),
        "assets": scene["assets"].take(),
    });
    scene["surfaces"] = json!([]);
    scene["assets"] = json!([]);
    scene["uses"] = json!(["../models/lib.json"]);
    (scene, lib)
}

#[test]
fn load_path_resolves_libraries_relative_to_the_scene() {
    let (scene, lib) = split_scene();
    let root = temp_tree(
        "uses",
        &[("scenes/s.json", scene.clone()), ("models/lib.json", lib)],
    );
    let loaded = load_path(&root.join("scenes/s.json")).unwrap();
    let inline = build(&v2_base()).unwrap();
    assert_eq!(format!("{:?}", loaded.world), format!("{inline:?}"));
    assert_eq!(loaded.desc.uses, vec!["../models/lib.json".to_string()]);

    // `load` alone does not read libraries: references stay unresolved.
    let e = build(&scene).unwrap_err();
    assert!(matches!(e, SceneError::UnknownRef { .. }), "{e:?}");

    // A name in both a library and the scene is a duplicate.
    let mut dup = scene.clone();
    dup["surfaces"] = json!([{ "id": "stone", "ramp": "#", "dark": "#000000", "lit": "#ffffff" }]);
    std::fs::write(root.join("scenes/dup.json"), dup.to_string()).unwrap();
    assert_eq!(
        load_path(&root.join("scenes/dup.json")).unwrap_err(),
        SceneError::DuplicateId("stone".into())
    );

    // Missing library and absolute paths are I/O errors naming the path.
    let mut missing = scene.clone();
    missing["uses"] = json!(["../models/none.json"]);
    std::fs::write(root.join("scenes/missing.json"), missing.to_string()).unwrap();
    match load_path(&root.join("scenes/missing.json")) {
        Err(SceneError::Io { path, .. }) => assert!(path.ends_with("none.json"), "{path}"),
        other => panic!("{other:?}"),
    }
    let mut abs = scene;
    let abs_lib = root.join("models/lib.json");
    abs["uses"] = json!([abs_lib.display().to_string()]);
    std::fs::write(root.join("scenes/abs.json"), abs.to_string()).unwrap();
    assert!(matches!(
        load_path(&root.join("scenes/abs.json")),
        Err(SceneError::Io { .. })
    ));
    std::fs::remove_dir_all(&root).ok();
}

#[test]
fn asset_library_schema_is_checked() {
    assert!(load_assets(r#"{"schema":"omni-assets","version":1}"#).is_ok());
    assert_eq!(
        load_assets(r#"{"schema":"omni-scene","version":1}"#),
        Err(SceneError::Schema("omni-scene".into()))
    );
    assert_eq!(
        load_assets(r#"{"schema":"omni-assets","version":2}"#),
        Err(SceneError::Version(2))
    );
    assert!(matches!(
        load_assets(r#"{"schema":"omni-assets","version":1,"extra":1}"#),
        Err(SceneError::Json(_))
    ));
}

fn walker_sim() -> Simulation {
    let w = build(&v2_base()).unwrap();
    Simulation::new(w, SimConfig::default())
}

#[test]
fn walking_drives_pose_and_facing_from_distance() {
    let hero = ObjectId(1);
    let mut sim = walker_sim();
    // Tick 0 is the rest pose with the authored facing.
    let rest = sim.world().pose(hero).unwrap().clone();
    assert!(rest
        .rotations
        .iter()
        .all(|q| q.angle_between(omni_core::Pose::rest(1).rotations[0]) < 1e-6));
    assert_eq!(rest.lift, 0.0);
    assert!((sim.world().visual(hero).unwrap().yaw - 30f32.to_radians()).abs() < 1e-6);

    let mut poses = Vec::new();
    for _ in 0..40 {
        sim.step();
        poses.push(sim.world().pose(hero).unwrap().clone());
    }
    // Moving +Y: faces +Y (yaw π/2) and the legs swing.
    let yaw = sim.world().visual(hero).unwrap().yaw;
    assert!((yaw - std::f32::consts::FRAC_PI_2).abs() < 1e-5, "{yaw}");
    assert!(poses.windows(2).any(|p| p[0] != p[1]));
    let max_swing = poses
        .iter()
        .map(|p| p.rotations[0].to_axis_angle().1)
        .fold(0.0_f32, f32::max);
    assert!(max_swing > 20f32.to_radians(), "{max_swing}");

    // The pose equals the cycle evaluated at the distance actually walked.
    let walked = sim.world().entity(hero).unwrap().aabb.min.y - -5.0;
    let walk = sim
        .world()
        .visual_asset(VisualId(1))
        .unwrap()
        .walk()
        .unwrap();
    let expect = walk.pose(walked);
    let got = sim.world().pose(hero).unwrap();
    for (a, b) in expect.rotations.iter().zip(&got.rotations) {
        assert!(a.angle_between(*b) < 1e-3);
    }
    assert!((expect.lift - got.lift).abs() < 1e-4);

    // Static entities keep their rest pose.
    assert!(sim.world().pose(ObjectId(0)).is_some());
}

#[test]
fn walk_pose_is_deterministic_and_collision_is_unchanged() {
    let run = |v: &Value| {
        let mut sim = Simulation::new(build(v).unwrap(), SimConfig::default());
        for _ in 0..600 {
            sim.step();
        }
        sim
    };
    let a = run(&v2_base());
    let b = run(&v2_base());
    assert_eq!(format!("{:?}", a.world()), format!("{:?}", b.world()));

    // Same boxes without visuals end at the same collision positions.
    let mut plain = v2_base();
    for e in plain["entities"].as_array_mut().unwrap() {
        e.as_object_mut().unwrap().remove("visual");
    }
    let c = run(&plain);
    for (x, y) in a.world().entities().iter().zip(c.world().entities()) {
        assert_eq!(x.aabb, y.aabb);
    }
    // The walker stopped at its last waypoint: pose frozen, path finished.
    assert_eq!(
        a.world().entity(ObjectId(1)).unwrap().aabb.min,
        Vec3::new(0.0, 4.0, 0.0)
    );
}

#[test]
fn lights_toggle_at_runtime() {
    let mut sim = walker_sim();
    let mut lamp = sim.world().lights()[0];
    lamp.enabled = false;
    sim.set_light(LightId(0), lamp).unwrap();
    assert!(!sim.world().lights()[0].enabled);
    assert!(sim.set_light(LightId(9), lamp).is_err());
}

#[test]
fn shipped_v2_scenes_load_via_load_path() {
    let mut count = 0;
    for entry in std::fs::read_dir(scenes_dir()).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let loaded = load_path(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        if loaded.desc.version == 2 {
            count += 1;
            assert!(!loaded.world.visuals().is_empty(), "{}", path.display());
        }
        assert_eq!(scene_dir_of(&path), scenes_dir().as_path());
    }
    assert!(count >= 4, "{count} v2 sample scenes");
}

fn scene_dir_of(p: &Path) -> &Path {
    p.parent().unwrap()
}
